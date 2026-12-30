//! Local NDJSON transport. No model or service work runs on the GPUI thread.
use crate::workspace::Desktop;
use gpui::Context;
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    io::{BufRead, BufReader, Write},
    path::PathBuf,
    process::{Command, Stdio},
    sync::mpsc,
    time::Duration,
};

#[derive(Deserialize, Default)]
pub struct Board {
    pub unread: usize,
    pub inbox: Vec<[String; 3]>,
    pub tasks: Vec<[String; 2]>,
    pub jobs: Vec<[String; 4]>,
    pub skills: Vec<String>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Event {
    pub kind: String,
    pub board: Option<Box<Board>>,
    pub run: u64,
    pub text: String,
    pub ticket: String,
    pub name: String,
    pub details: String,
}

pub struct Run {
    pub id: u64,
    pub chat: usize,
    pub stream: String,
    pub output: String,
    pub status: String,
    pub approval: Option<Event>,
}

pub fn connect(cx: &mut Context<Desktop>) -> mpsc::Sender<Value> {
    let (send, commands) = mpsc::channel::<Value>();
    let (events, inbox) = async_channel::bounded::<Event>(512);
    std::thread::spawn(move || {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut command = Command::new(root.join("target/hermes-runtime/.venv/Scripts/python.exe"));
        command
            .current_dir(&root)
            .arg("-u")
            .arg(root.join("services/harness/worker.py"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x08000000);
        }
        if let Ok(mut child) = command.spawn() {
            let mut input = child.stdin.take().unwrap();
            std::thread::spawn(move || {
                for value in commands {
                    if writeln!(input, "{value}").is_err() {
                        break;
                    }
                }
            });
            for line in BufReader::new(child.stdout.take().unwrap())
                .lines()
                .map_while(Result::ok)
            {
                if let Ok(event) = serde_json::from_str::<Event>(&line) {
                    if events.send_blocking(event).is_err() {
                        break;
                    }
                }
            }
            let _ = child.wait();
        }
    });
    cx.spawn(async move |this, cx| {
        while let Ok(first) = inbox.recv().await {
            cx.background_executor()
                .timer(Duration::from_millis(24))
                .await;
            if this
                .update(cx, |desktop, cx| {
                    desktop.event(first);
                    while let Ok(event) = inbox.try_recv() {
                        desktop.event(event);
                    }
                    desktop.refresh_reply();
                    cx.notify();
                })
                .is_err()
            {
                return;
            }
        }
        let _ = this.update(cx, |desktop, cx| {
            desktop.worker = None;
            if let Some(run) = &desktop.run {
                desktop.event(Event {
                    kind: "error".into(),
                    run: run.id,
                    text: "Hermes worker stopped. Check the local installation and retry.".into(),
                    ..Event::default()
                });
            }
            cx.notify();
        });
    })
    .detach();
    let _ = send.send(json!({"kind":"watch"}));
    send
}

impl Desktop {
    pub fn start(&mut self, prompt: &str, cx: &mut Context<Self>) -> bool {
        if self.run.is_some() || self.store.is_none() || prompt.trim().is_empty() {
            return false;
        }
        if prompt.len() > 32000 {
            self.warning = Some("Message too long. Split it into parts under 32 KB.".into());
            cx.notify();
            return false;
        }
        if self.worker.is_none() {
            self.worker = Some(connect(cx))
        }
        self.serial += 1;
        let id = self.serial;
        let chat = &mut self.chats[self.active];
        let workspace = chat.session.workspace.clone();
        let history: Vec<_> = chat
            .session
            .prompt_history()
            .into_iter()
            .map(|(role, text)| json!({"role":role,"content":text}))
            .collect();
        let mode = chat.mode.clone();
        let grant = chat.grant.clone();
        let n = chat.session.messages().len();
        if n == 0 {
            chat.title = prompt
                .trim()
                .lines()
                .next()
                .unwrap()
                .chars()
                .take(38)
                .collect::<String>()
                .into();
        }
        chat.session.submit(prompt);
        chat.transcript.splice(n..n, 2);
        self.save(self.active);
        self.run = Some(Run {
            id,
            chat: self.active,
            stream: String::new(),
            output: String::new(),
            status: "Starting…".into(),
            approval: None,
        });
        self.refresh_reply();
        self.post(
            json!({"kind":"turn","run":id,"prompt":prompt,"history":history,"workspace":workspace,"mode":mode,"grant":grant}),
        );
        true
    }

    fn post(&mut self, value: Value) {
        if self.worker.as_ref().is_none_or(|w| w.send(value).is_err()) {
            self.worker = None;
            if let Some(run) = &self.run {
                self.event(Event {
                    kind: "error".into(),
                    run: run.id,
                    text: "Worker disconnected. Retry the message.".into(),
                    ..Event::default()
                });
            }
        }
    }

    fn refresh_reply(&mut self) {
        let Some(run) = &self.run else { return };
        let chat = &mut self.chats[run.chat];
        let text = if !run.output.is_empty() {
            &run.output
        } else if run.stream.is_empty() {
            &run.status
        } else {
            &run.stream
        };
        chat.session.reply(text, !run.stream.is_empty());
        chat.refresh_last();
    }

    pub fn decide(&mut self, allow: bool, cx: &mut Context<Self>) {
        if let Some(run) = &mut self.run {
            if let Some(request) = run.approval.take() {
                let id = run.id;
                run.status = "Waiting for Hermes…".into();
                self.post(json!({"kind":"decide","run":id,"ticket":request.ticket,"allow":allow}));
                cx.notify();
            }
        }
    }

    pub fn stop(&mut self, cx: &mut Context<Self>) {
        if let Some(run) = &mut self.run {
            run.approval = None;
            run.status = "Stopping…".into();
            let id = run.id;
            self.post(json!({"kind":"stop","run":id}));
            cx.notify();
        }
    }

    fn event(&mut self, event: Event) {
        if let Some(board) = event.board {
            self.board = *board;
            return;
        }
        if event.kind == "scheduler_error" {
            self.warning = Some(event.text);
            return;
        }
        let Some(run) = self.run.as_mut().filter(|r| r.id == event.run) else {
            return;
        };
        match event.kind.as_str() {
            "profile" => {
                let chat = &mut self.chats[run.chat];
                chat.mode = event.name;
                chat.grant = event.ticket;
                run.approval = None;
            }
            "trace" => {
                self.chats[run.chat].session.record(format!(
                    "{}  ·  {}",
                    event.name.replace('_', " "),
                    event.text
                ));
                run.output.clear();
            }
            "output" => {
                run.output = event.text;
            }
            "status" => {
                run.approval = None;
                run.status = event.text;
            }
            "approval" => {
                run.approval = Some(event);
            }
            "delta" => {
                run.stream.push_str(&event.text);
                run.status = "Streaming…".into();
            }
            "done" | "error" => {
                let index = run.chat;
                let chat = &mut self.chats[index];
                chat.session.reply(&event.text, event.kind == "done");
                chat.refresh_last();
                self.run = None;
                self.save(index);
            }
            _ => (),
        }
    }
}
