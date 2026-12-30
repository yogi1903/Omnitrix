use gpui::Focusable;
use gpui::{
    prelude::*, px, App, Context, Entity, ListAlignment, ListState, ScrollHandle, SharedString,
    Window,
};
use gpui_component::input::{InputEvent, InputState};
use omni_session::{Scope, Session, PRIVACY, SAMPLE, SHORTCUTS};

pub struct Chat {
    pub title: SharedString,
    pub session: Session,
    pub draft: Entity<InputState>,
    pub transcript: ListState,
}

impl Chat {
    fn new(title: SharedString, scope: Scope, window: &mut Window, cx: &mut App) -> Self {
        // One editor per chat keeps selections, IME state and undo histories separate.
        let draft = cx.new(|cx| {
            InputState::new(window, cx)
                .auto_grow(2, 5)
                .placeholder("Write a message to the local simulator…")
        });
        Self {
            title,
            session: Session::new(scope),
            draft,
            transcript: ListState::new(0, ListAlignment::Bottom, px(120.)),
        }
    }

    pub fn shared(&self) -> bool {
        self.session.scope() == Scope::Shared
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Command {
    New,
    Switch(usize),
    Example(&'static str),
    Clear,
}

pub struct Choice {
    pub command: Command,
    pub title: SharedString,
    pub hint: SharedString,
}

pub struct Desktop {
    pub chats: Vec<Chat>,
    pub active: usize,
    pub search: Entity<InputState>,
    pub palette: bool,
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
        let chats = vec![
            Chat::new("Private notes".into(), Scope::Private, window, cx),
            Chat::new("Shared project".into(), Scope::Shared, window, cx),
        ];
        let this = Self {
            chats,
            active: 0,
            search,
            palette: false,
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
        self.palette = show;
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
        for (index, chat) in self.chats.iter().enumerate() {
            choices.push(Choice {
                command: Command::Switch(index),
                title: chat.title.clone(),
                hint: match index {
                    0..=8 => format!("Alt+{}", index + 1).into(),
                    _ => "Private".into(),
                },
            });
        }
        for (prompt, label) in [
            (SAMPLE, "Run sample conversation"),
            (PRIVACY, PRIVACY),
            (SHORTCUTS, SHORTCUTS),
        ] {
            choices.push(Choice {
                command: Command::Example(prompt),
                title: label.into(),
                hint: "Sample".into(),
            });
        }
        if !self.chat().session.messages().is_empty() {
            choices.push(Choice {
                command: Command::Clear,
                title: "Clear this conversation".into(),
                hint: "Active chat".into(),
            });
        }
        choices.retain(|choice| choice.title.to_lowercase().contains(&query));
        choices
    }

    pub fn execute(&mut self, command: Command, window: &mut Window, cx: &mut Context<Self>) {
        match command {
            Command::New => {
                self.active = self.chats.len();
                self.chats.push(Chat::new(
                    format!("Private chat {}", self.active - 1).into(),
                    Scope::Private,
                    window,
                    cx,
                ));
                self.rail_scroll.scroll_to_bottom();
            }
            Command::Switch(index) => {
                if index >= self.chats.len() {
                    return;
                }
                self.active = index;
                self.rail_scroll.scroll_to_item(index);
            }
            Command::Example(text) => self.append(text),
            Command::Clear => {
                let chat = &mut self.chats[self.active];
                chat.session.clear();
                chat.transcript.reset(0);
            }
        }
        self.show_palette(false, window, cx);
    }

    fn append(&mut self, text: &str) {
        let chat = &mut self.chats[self.active];
        let old_len = chat.session.messages().len();
        if chat.session.submit(text) {
            let new_len = chat.session.messages().len();
            chat.transcript.splice(old_len..old_len, new_len - old_len);
            // The appended rows have no measured height until the next layout.
            chat.transcript.scroll_to(gpui::ListOffset {
                item_ix: new_len,
                offset_in_item: px(0.),
            });
        }
    }

    pub fn send(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.chat().draft.read(cx).value();
        if !text.trim().is_empty() {
            self.append(&text);
            self.chat()
                .draft
                .update(cx, |input, cx| input.set_value("", window, cx));
        }
        self.focus_editor(window, cx);
        cx.notify();
    }
}
