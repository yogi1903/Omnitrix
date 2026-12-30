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
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub activity: Vec<String>,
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
                activity: Vec::new(),
                speaker: Speaker::You,
                text: prompt.into(),
            },
            Message {
                activity: Vec::new(),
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

    pub fn record(&mut self, event: String) {
        if let Some(reply) = self.messages.last_mut() {
            if reply.activity.len() == 96 {
                reply.activity.remove(0);
            }
            reply.activity.push(event);
        }
    }

    // Preserve the user's question and the tail of a large build or diff.
    // Timeline and raw streaming diagnostics never enter the model prompt.
    pub fn prompt_history(&self) -> Vec<(&'static str, String)> {
        fn excerpt(text: &str, limit: usize) -> String {
            if text.len() <= limit {
                return text.to_owned();
            }
            let left = text.floor_char_boundary(limit / 2);
            let right = text.ceil_char_boundary(text.len() - limit / 2);
            format!(
                "{}\n[… clipped. Read the original again for exact content …]\n{}",
                &text[..left],
                &text[right..]
            )
        }
        let mut remaining = 32_000;
        let mut out = Vec::new();
        for [user, reply] in self.messages.as_chunks::<2>().0.iter().rev() {
            if reply.speaker != Speaker::Hermes {
                break;
            }
            if user.text.starts_with("/mode ") {
                continue;
            }
            let question = excerpt(&user.text, 3000);
            let answer = excerpt(&reply.text, 5200);
            if out.len() >= 24 || question.len() + answer.len() > remaining {
                break;
            }
            remaining -= question.len() + answer.len();
            out.push(("assistant", answer));
            out.push(("user", question));
        }
        out.reverse();
        out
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
    fn large_build_retains_prior_task_and_tail() {
        let mut session = Session::default();
        session.submit("Keep this task");
        session.reply("ok", true);
        session.submit("/build cargo test");
        session.record("Details only for the user".into());
        session.reply(&format!("{}failed test", "🧪".repeat(8000)), true);
        let history = session.prompt_history();
        assert_eq!(history.len(), 4);
        assert!(history[3].1.ends_with("failed test"));
        assert!(history[3].1.len() < 5500);
    }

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
