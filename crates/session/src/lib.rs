//! An exchange always has a reply slot, including while streaming or interrupted.
pub mod hermes;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Scope {
    #[default]
    Private,
    Shared,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Speaker {
    You,
    Hermes,
    Notice,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Message {
    pub speaker: Speaker,
    pub text: Arc<str>,
}

#[derive(Default, Serialize, Deserialize)]
pub struct Session {
    scope: Scope,
    #[serde(default)]
    pub workspace: Option<String>,
    messages: Vec<Message>,
}

pub const SAMPLE: &str = "What can you help me with?";
pub const TIME_PROMPT: &str = "/time";
pub const RECALL_PROMPT: &str = "/recall my preferences";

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

    pub fn submit(&mut self, prompt: &str) -> bool {
        if prompt.trim().is_empty() {
            return false;
        }
        self.messages.extend([
            Message {
                speaker: Speaker::You,
                text: prompt.into(),
            },
            Message {
                speaker: Speaker::Notice,
                text: "Interrupted before completion.".into(),
            },
        ]);
        true
    }

    pub fn reply(&mut self, text: &str, completed: bool) {
        if let Some(last) = self.messages.last_mut() {
            last.text = text.into();
            last.speaker = if completed {
                Speaker::Hermes
            } else {
                Speaker::Notice
            };
        }
    }

    // Never feed a failed, interrupted or pending tool request back to the model.
    pub fn context(&self) -> &[Message] {
        let mut start = self.messages.len();
        let mut bytes = 0;
        for [user, reply] in self.messages.as_chunks::<2>().0.iter().rev() {
            bytes += user.text.len() + reply.text.len();
            if reply.speaker != Speaker::Hermes
                || bytes > 16000
                || self.messages.len() - start >= 24
            {
                break;
            }
            start -= 2;
        }
        &self.messages[start..]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn snapshots_preserve_only_completed_context() {
        let mut session = Session::default();
        assert!(!session.submit("  "));
        session.submit("Hello\nనమస్కారం 🪴");
        assert!(session.context().is_empty());
        session.reply("partial", false);
        assert!(session.context().is_empty());
        session.reply("done", true);
        assert_eq!(session.context().len(), 2);
        assert!(Session::new(Scope::Shared).messages().is_empty());
        session.clear();
        assert!(session.messages().is_empty());
    }
}
