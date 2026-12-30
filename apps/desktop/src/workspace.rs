use gpui::Focusable;
use gpui::{
    prelude::*, px, App, Context, Entity, ListAlignment, ListState, ScrollHandle, SharedString,
    Window,
};
use gpui_component::input::{InputEvent, InputState};
use omni_session::hermes::{NOTICE, SKILLS};
use omni_session::{Scope, Session, RECALL_PROMPT, SAMPLE, TIME_PROMPT};

pub struct Chat {
    pub mode: String,
    pub grant: String,
    pub title: SharedString,
    pub session: Session,
    pub draft: Entity<InputState>,
    pub transcript: ListState,
}

impl Chat {
    fn new(
        title: SharedString,
        scope: Scope,
        window: &mut Window,
        cx: &mut Context<Desktop>,
    ) -> Self {
        // One editor per chat keeps selections, IME state and undo histories separate.
        let draft = cx.new(|cx| {
            InputState::new(window, cx)
                .auto_grow(2, 5)
                .placeholder("Ask Hermes, /remember a fact, or /recall a topic…")
        });
        let mut last = String::new();
        cx.subscribe(&draft, move |_, editor, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                let text = editor.read(cx).value();
                let command = if text.starts_with('/') {
                    text.split_whitespace().next().unwrap_or_default()
                } else {
                    ""
                };
                if last != command {
                    last = command.to_owned();
                    cx.notify();
                }
            }
        })
        .detach();
        Self {
            mode: "review".into(),
            grant: String::new(),
            title,
            session: Session::new(scope),
            draft,
            transcript: ListState::new(0, ListAlignment::Bottom, px(120.)),
        }
    }

    pub fn refresh_last(&mut self) {
        let n = self.session.messages().len();
        self.transcript.splice(n - 1..n, 1);
        self.transcript.scroll_to(gpui::ListOffset {
            item_ix: n,
            offset_in_item: px(0.),
        });
    }
    pub fn shared(&self) -> bool {
        self.session.scope() == Scope::Shared
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Command {
    New,
    OpenProject,
    Assistant,
    SavedSkill(usize),
    Detach,
    Switch(usize),
    Example(&'static str),
    Clear,
    ConfirmClear,
    Copy,
    Insert(&'static str),
    Review(ReviewKind),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ReviewKind {
    Skill(usize),
    Handover,
    Licence,
}

pub struct Review {
    pub kind: ReviewKind,
    pub editor: Entity<InputState>,
}

pub struct Choice {
    pub command: Command,
    pub title: SharedString,
    pub hint: SharedString,
}

pub struct Desktop {
    pub assistant: bool,
    pub last_unread: usize,
    pub board: crate::bridge::Board,
    pub assistant_focus: gpui::FocusHandle,
    pub approval_focus: gpui::FocusHandle,
    pub worker: Option<std::sync::mpsc::Sender<serde_json::Value>>,
    pub run: Option<crate::bridge::Run>,
    pub serial: u64,
    pub store: Option<crate::storage::Store>,
    pub warning: Option<String>,
    pub chats: Vec<Chat>,
    pub active: usize,
    pub search: Entity<InputState>,
    pub palette: bool,
    pub skills_only: bool,
    pub review: Option<Review>,
    pub selected: usize,
    pub results_scroll: ScrollHandle,
    pub rail_scroll: ScrollHandle,
}

impl Desktop {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search =
            cx.new(|cx| InputState::new(window, cx).placeholder("Find a chat or command…"));
        cx.subscribe(&search, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                this.highlight(0);
                cx.notify();
            }
        })
        .detach();
        let mut chats = Vec::new();
        let mut warning = None;
        let store = match crate::storage::Store::open().and_then(|store| Ok((store.load()?, store)))
        {
            Ok((saved, store)) => {
                for (title, session) in saved {
                    let mut chat = Chat::new(title.into(), Scope::Private, window, cx);
                    chat.transcript.reset(session.messages().len());
                    chat.session = session;
                    chats.push(chat);
                }
                Some(store)
            }
            Err(_) => {
                warning=Some("Chats locked or unreadable. Close other instances and restart. Sending disabled.".into());
                None
            }
        };
        if chats.is_empty() {
            chats.push(Chat::new("Private chat".into(), Scope::Private, window, cx));
        }
        let worker = store
            .as_ref()
            .is_some_and(|s| s.has_agenda())
            .then(|| crate::bridge::connect(cx));
        let this = Self {
            assistant: false,
            last_unread: 0,
            board: Default::default(),
            assistant_focus: cx.focus_handle(),
            approval_focus: cx.focus_handle(),
            worker,
            run: None,
            serial: 0,
            store,
            warning,
            active: chats.len() - 1,
            chats,
            search,
            palette: false,
            skills_only: false,
            review: None,
            selected: 0,
            results_scroll: ScrollHandle::new(),
            rail_scroll: ScrollHandle::new(),
        };
        this.focus_editor(window, cx);
        this
    }

    pub fn chat(&self) -> &Chat {
        &self.chats[self.active]
    }

    fn focus_editor(&self, window: &mut Window, cx: &App) {
        self.chat().draft.focus_handle(cx).focus(window);
    }

    pub fn show_palette(&mut self, show: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.review.is_some() || (show && self.run.is_some()) {
            return;
        }
        self.assistant = false;
        self.palette = show;
        self.skills_only = false;
        if show {
            self.highlight(0);
            self.search
                .update(cx, |input, cx| input.set_value("", window, cx));
            self.search.focus_handle(cx).focus(window);
        } else {
            self.focus_editor(window, cx);
        }
        cx.notify();
    }

    pub fn browse_skills(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.review.is_some() || self.run.is_some() {
            return;
        }
        self.show_palette(true, window, cx);
        self.skills_only = true;
    }

    pub fn highlight(&mut self, index: usize) {
        self.selected = index;
        self.results_scroll.scroll_to_item(index);
    }

    pub fn choices(&self, cx: &App) -> Vec<Choice> {
        let query = self.search.read(cx).value().trim().to_lowercase();
        let mut choices = vec![Choice {
            command: Command::New,
            title: "New private chat".into(),
            hint: "Ctrl+N".into(),
        }];
        choices.push(Choice {
            command: Command::Assistant,
            title: "Personal assistant".into(),
            hint: "Ctrl+I".into(),
        });
        for (index, chat) in self.chats.iter().enumerate() {
            choices.push(Choice {
                command: Command::Switch(index),
                title: chat.title.clone(),
                hint: match index {
                    0..=8 => format!("Alt+{}", index + 1).into(),
                    _ if chat.shared() => "Shared demo".into(),
                    _ => "Private".into(),
                },
            });
        }
        choices.push(Choice {
            command: Command::OpenProject,
            title: "Open project in new chat".into(),
            hint: "Ctrl+O".into(),
        });
        if self.chat().session.workspace.is_some() {
            choices.push(Choice {
                command: Command::Detach,
                title: "Disconnect project folder".into(),
                hint: "This chat".into(),
            });
            for (prompt, label) in [
                ("/mode review", "Permissions · Review every action"),
                ("/mode read-only", "Permissions · Read only"),
                ("/mode ask", "Permissions · Ask before edits and builds"),
                (
                    "/mode trusted",
                    "Permissions · Trusted project (auto edits and builds)",
                ),
                ("/undo", "Undo last project edit turn"),
                ("/symbols", "Project symbol outline"),
                ("/diff", "Git diff · working tree"),
                ("/diff --cached", "Git diff · staged"),
                ("/ls", "List workspace files"),
                ("/mcp", "Discover MCP tools"),
            ] {
                choices.push(Choice {
                    command: Command::Example(prompt),
                    title: label.into(),
                    hint: prompt.into(),
                });
            }
            for (prefix, label) in [
                ("/build ", "Build and test · offline Linux"),
                ("/edit ", "Review multiple file edits"),
                ("/search ", "Search project text"),
                ("/symbols ", "Find definitions"),
                ("/lines ", "Read lines · file#1-80"),
                ("/check ", "Check syntax and lint"),
                ("/run ", "Sandbox terminal"),
                ("/read ", "Read file"),
                ("/write ", "Review file edit"),
                ("/mcp ", "Call an MCP tool"),
            ] {
                choices.push(Choice {
                    command: Command::Insert(prefix),
                    title: label.into(),
                    hint: prefix.into(),
                });
            }
        }
        if self.chat().session.workspace.is_none() {
            for (prompt, label) in [
                ("/inbox", "Read assistant inbox"),
                ("/tasks", "Open tasks"),
                ("/completed", "Completed tasks"),
                ("/jobs", "Reminders and scheduled prompts"),
                ("/agenda", "Calendar · next seven days"),
                ("/skills", "My saved skills"),
                ("/notes", "Recent notes"),
            ] {
                choices.push(Choice {
                    command: Command::Example(prompt),
                    title: label.into(),
                    hint: prompt.into(),
                });
            }
            for (prefix, label) in [
                ("/remind ", "Set a reminder"),
                ("/schedule ", "Schedule a Hermes prompt"),
                ("/todo ", "Add a task"),
                ("/done ", "Complete a task"),
                ("/reopen ", "Reopen task"),
                ("/dismiss ", "Mark inbox item read"),
                ("/message ", "Open an inbox message by ID"),
                ("/pause ", "Pause recurring job"),
                ("/resume ", "Resume recurring job"),
                ("/cancel ", "Cancel schedule"),
                ("/browse ", "Browse a public page"),
                ("/feed ", "Read RSS or Atom"),
                ("/event ", "Save calendar event"),
                ("/draft ", "Create unsent email draft"),
                ("/notes ", "Search notes"),
                ("/skill-save ", "Save personal skill"),
                ("/use ", "Run personal skill"),
                ("/skill-delete ", "Remove personal skill"),
            ] {
                choices.push(Choice {
                    command: Command::Insert(prefix),
                    title: label.into(),
                    hint: prefix.into(),
                });
            }
        }
        choices.push(Choice {
            command: Command::Example("/memories"),
            title: "Browse Hindsight facts".into(),
            hint: "/memories".into(),
        });
        for (prefix, label) in [
            ("/ask ", "Ask with Hindsight sources"),
            ("/correct ", "Correct a memory by ID"),
            ("/forget ", "Retire a memory by ID"),
            ("/restore ", "Restore a memory by ID"),
            ("/remember ", "Remember a fact in Hindsight"),
            ("/recall ", "Recall from Hindsight"),
            ("/note ", "Save a local note"),
        ] {
            choices.push(Choice {
                command: Command::Insert(prefix),
                title: label.into(),
                hint: prefix.into(),
            });
        }
        for (prompt, label) in [
            (SAMPLE, "Ask Hermes what it can do"),
            (TIME_PROMPT, TIME_PROMPT),
            (RECALL_PROMPT, RECALL_PROMPT),
        ] {
            choices.push(Choice {
                command: Command::Example(prompt),
                title: label.into(),
                hint: "Hermes".into(),
            });
        }
        if !self.chat().session.messages().is_empty() {
            choices.push(Choice {
                command: Command::Copy,
                title: "Copy last reply".into(),
                hint: "Clipboard".into(),
            });
            choices.push(Choice {
                command: Command::Review(ReviewKind::Handover),
                title: "Review handover in a new chat".into(),
                hint: "Ctrl+H".into(),
            });
            choices.push(Choice {
                command: Command::ConfirmClear,
                title: "Clear saved conversation permanently".into(),
                hint: "Active chat".into(),
            });
        }
        choices.push(Choice {
            command: Command::Review(ReviewKind::Licence),
            title: "Open-source credits, licences and notices".into(),
            hint: "FOSS".into(),
        });
        if self.skills_only {
            choices.clear();
        }
        if self.chat().session.workspace.is_none() {
            for (i, name) in self.board.skills.iter().enumerate() {
                choices.push(Choice {
                    command: Command::SavedSkill(i),
                    title: name.clone().into(),
                    hint: "My skill".into(),
                });
            }
        }
        for (i, skill) in SKILLS.iter().enumerate() {
            choices.push(Choice {
                command: Command::Review(ReviewKind::Skill(i)),
                title: skill.title.into(),
                hint: "Hermes skill".into(),
            });
        }
        choices.retain(|choice| {
            choice.title.to_lowercase().contains(&query)
                || choice.hint.to_lowercase().contains(&query)
        });
        choices
    }

    pub fn execute(&mut self, command: Command, window: &mut Window, cx: &mut Context<Self>) {
        if self.review.is_some() || self.run.is_some() {
            return;
        }
        if command == Command::Assistant {
            self.palette = false;
            self.assistant = !self.assistant;
            if self.assistant {
                self.assistant_focus.focus(window);
            } else {
                self.focus_editor(window, cx);
            }
            cx.notify();
            return;
        }
        self.assistant = false;
        match command {
            Command::Assistant => unreachable!(),
            Command::SavedSkill(i) => {
                if let Some(name) = self.board.skills.get(i) {
                    let command = format!("/use {name} ");
                    self.personal_action(command, true, window, cx);
                }
                return;
            }
            Command::Detach => {
                self.chats[self.active].session.workspace = None;
                self.chats[self.active].mode = "review".into();
                self.chats[self.active].grant.clear();
                self.save(self.active);
            }
            Command::OpenProject => {
                let picker = cx.prompt_for_paths(gpui::PathPromptOptions {
                    files: false,
                    directories: true,
                    multiple: false,
                    prompt: Some("Open project".into()),
                });
                cx.spawn_in(window, async move |this, cx| {
                    if let Ok(Ok(Some(paths))) = picker.await {
                        let Some(path) = paths.first() else { return };
                        let _ = this.update_in(cx, |desktop, window, cx| {
                            if desktop.run.is_some() || desktop.review.is_some() {
                                return;
                            }
                            let Some(folder) = path.to_str() else { return };
                            let folder = folder.strip_prefix(r"\\?\").unwrap_or(folder);
                            if folder.starts_with("\\\\")
                                || folder.starts_with("UNC\\")
                                || path.parent().is_none()
                            {
                                desktop.warning = Some("Select a local project directory.".into());
                                cx.notify();
                                return;
                            }
                            desktop.execute(Command::New, window, cx);
                            let chat = &mut desktop.chats[desktop.active];
                            chat.session.workspace = Some(folder.to_owned());
                            if let Some(name) = path.file_name() {
                                chat.title = name.to_string_lossy().to_string().into();
                            }
                            desktop.save(desktop.active);
                            cx.notify();
                        });
                    }
                })
                .detach();
            }
            Command::Review(kind) => {
                let text: SharedString = match kind {
                    ReviewKind::Skill(i) => SKILLS[i].instructions().into(),
                    ReviewKind::Handover => {
                        let Some(text) = self.chat().session.handover() else {
                            return;
                        };
                        text.into()
                    }
                    ReviewKind::Licence => {
                        format!("{}\n\n{NOTICE}", include_str!("../../../THIRD_PARTY.md")).into()
                    }
                };
                let editor = cx.new(|cx| {
                    InputState::new(window, cx)
                        .multi_line(true)
                        .default_value(text)
                });
                self.palette = false;
                editor.focus_handle(cx).focus(window);
                self.review = Some(Review { kind, editor });
                cx.notify();
                return;
            }
            Command::New => {
                self.active = self.chats.len();
                self.chats.push(Chat::new(
                    format!("Private chat {}", self.active + 1).into(),
                    Scope::Private,
                    window,
                    cx,
                ));
                for i in self.active.saturating_sub(1)..=self.active {
                    self.save(i);
                }
                self.rail_scroll.scroll_to_bottom();
            }
            Command::Switch(index) => {
                if index >= self.chats.len() {
                    return;
                }
                self.active = index;
                self.rail_scroll.scroll_to_item(index);
            }
            Command::Example(text) => {
                self.start(text, cx);
            }
            Command::Copy => {
                if let Some(last) = self.chat().session.messages().last() {
                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(last.text.to_string()));
                }
            }
            Command::Insert(prefix) => {
                self.chat().draft.update(cx, |input, cx| {
                    let text = format!("{prefix}{}", input.value());
                    input.set_value("", window, cx);
                    input.insert(text, window, cx);
                });
            }
            Command::Clear => {
                self.show_palette(true, window, cx);
                self.search.update(cx, |s, cx| {
                    s.set_value("Clear saved conversation permanently", window, cx)
                });
                return;
            }
            Command::ConfirmClear => {
                let chat = &mut self.chats[self.active];
                chat.session.clear();
                chat.transcript.reset(0);
                chat.title = "Private chat".into();
                self.save(self.active);
            }
        }
        self.show_palette(false, window, cx);
    }

    pub fn personal_action(
        &mut self,
        text: String,
        draft: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.run.is_some() || self.review.is_some() {
            return;
        }
        self.assistant = false;
        if self.chat().session.workspace.is_some()
            || self.chat().shared()
            || (draft && !self.chat().draft.read(cx).value().is_empty())
        {
            self.execute(Command::New, window, cx);
        }
        if draft {
            self.chat()
                .draft
                .update(cx, |input, cx| input.insert(text, window, cx));
        } else {
            self.start(&text, cx);
        }
        self.show_palette(false, window, cx);
    }

    pub fn finish_review(&mut self, apply: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(review) = self.review.take() else {
            return;
        };
        if apply && review.kind != ReviewKind::Licence {
            let text = review.editor.read(cx).value();
            if !text.trim().is_empty() {
                if review.kind == ReviewKind::Handover {
                    let scope = self.chat().session.scope();
                    self.active = self.chats.len();
                    self.chats.push(Chat::new(
                        format!("Handover {}", self.active + 1).into(),
                        scope,
                        window,
                        cx,
                    ));
                    for i in self.active.saturating_sub(1)..=self.active {
                        self.save(i);
                    }
                    self.rail_scroll.scroll_to_bottom();
                }
                self.chat().draft.update(cx, |input, cx| {
                    let block = if input.value().is_empty() {
                        format!("{text}\n\n")
                    } else {
                        format!("\n\n{text}\n\n")
                    };
                    input.insert(block, window, cx);
                });
            }
        }
        self.show_palette(false, window, cx);
    }

    pub fn save(&mut self, index: usize) {
        let chat = &self.chats[index];
        if let Some(store) = &self.store {
            self.warning = store
                .save(index, &chat.title, &chat.session)
                .err()
                .map(|_| "Could not save this chat. Check disk space and permissions.".into());
        }
    }

    pub fn send(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.chat().draft.read(cx).value();
        if self.start(&text, cx) {
            self.chat()
                .draft
                .update(cx, |input, cx| input.set_value("", window, cx));
        }
        self.focus_editor(window, cx);
        cx.notify();
    }
}
