//! Deterministic local simulator. No GUI, network, credentials or filesystem access.
pub mod hermes;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Scope {
    #[default]
    Private,
    Shared,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Speaker {
    You,
    Simulator,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Message {
    pub speaker: Speaker,
    pub text: Arc<str>,
}

#[derive(Default)]
pub struct Session {
    scope: Scope,
    messages: Vec<Message>,
}

pub const SAMPLE: &str = "What comes next for Omnitrix?";
pub const PRIVACY: &str = "Who can see this conversation?";
pub const SHORTCUTS: &str = "Show keyboard shortcuts";

impl Session {
    pub fn new(scope: Scope) -> Self {
        Self {
            scope,
            ..Self::default()
        }
    }

    pub fn scope(&self) -> Scope {
        self.scope
    }

    pub fn messages(&self) -> &[Message] {
        &self.messages
    }

    pub fn clear(&mut self) {
        self.messages.clear();
    }

    /// A sample and a typed prompt follow the same path, always scoped to this session.
    pub fn submit(&mut self, prompt: &str) -> bool {
        if prompt.trim().is_empty() {
            return false;
        }
        let reply: Arc<str> = match (prompt.trim(), self.scope) {
            (SAMPLE, Scope::Private) => "Private demo: measure scrolling and input latency before adding live agents.".into(),
            (SAMPLE, Scope::Shared) => "Shared demo: desktop first. The TUI will reuse the session model.".into(),
            (PRIVACY, Scope::Private) => "These notes stay in this private chat on this device. Closing the app discards them.".into(),
            (PRIVACY, Scope::Shared) => "This is a simulated shared project. Nobody else receives messages and private chats are kept separate.".into(),
            (SHORTCUTS, _) => "Ctrl+K    Find a chat or command\nCtrl+N    New private chat\nCtrl+J    Browse Hermes skills\nCtrl+H    Review handover\nCtrl+Enter    Apply reviewed draft\nAlt+1–9    Switch chats\nEnter    Send\nShift+Enter    New line\nEsc    Dismiss".into(),
            _ => {
                let words = prompt.split_whitespace().count();
                format!("Received {words} {} locally. This offline simulator has no live model. Try a sample from Ctrl+K.", if words == 1 { "word" } else { "words" }).into()
            }
        };
        self.messages.extend([
            Message {
                speaker: Speaker::You,
                text: prompt.into(),
            },
            Message {
                speaker: Speaker::Simulator,
                text: reply,
            },
        ]);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switching_and_clearing_cannot_mix_scopes() {
        let mut private = Session::default();
        let mut project = Session::new(Scope::Shared);
        private.submit("only in private");
        private.submit(SAMPLE);
        assert!(project.messages().is_empty());
        project.submit(SAMPLE);
        assert_ne!(private.messages()[3], project.messages()[1]);
        assert!(project
            .messages()
            .iter()
            .all(|m| !m.text.contains("only in private")));
        project.clear();
        assert!(project.messages().is_empty());
        assert_eq!(project.scope(), Scope::Shared);
        assert_eq!(private.messages().len(), 4);
        assert_eq!(&*private.messages()[0].text, "only in private");
    }

    #[test]
    fn preserves_mixed_script_and_line_breaks_and_rejects_blank_input() {
        let mut session = Session::default();
        assert!(!session.submit(" \r\n\t"));
        let prompt = "  Hello\nనమస్కారం 🪴";
        assert!(session.submit(prompt));
        assert_eq!(session.messages().len(), 2);
        assert_eq!(&*session.messages()[0].text, prompt);
        assert_eq!(session.messages()[1].speaker, Speaker::Simulator);
        assert!(session.messages()[1].text.contains("3 words"));
    }
}
