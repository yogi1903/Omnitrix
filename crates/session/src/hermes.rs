//! Reviewed Hermes Agent material. See third_party/hermes/README.md and LICENSE.
use crate::{Scope, Session};

pub const NOTICE: &str = concat!(
    include_str!("../../../third_party/hermes/NOTICE.txt"),
    "\n\n",
    include_str!("../../../third_party/hermes/LICENSE")
);

pub struct Skill {
    pub title: &'static str,
    source: &'static str,
}

impl Skill {
    pub fn author(&self) -> &'static str {
        self.source
            .lines()
            .find_map(|line| line.strip_prefix("author: "))
            .expect("bundled author")
    }

    // Only the pinned files below are accepted. No YAML deserialization or dynamic includes.
    pub fn instructions(&self) -> &'static str {
        self.source
            .split_once("\n---")
            .expect("bundled front matter")
            .1
            .trim()
    }
}

macro_rules! skill {
    ($title:literal, $path:literal) => {
        Skill {
            title: $title,
            source: include_str!(concat!(
                "../../../third_party/hermes/skills/",
                $path,
                "/SKILL.md"
            )),
        }
    };
}

pub const SKILLS: &[Skill] = &[
    skill!("Meeting action items", "productivity/meeting-action-items"),
    skill!(
        "Document to action items",
        "productivity/document-to-action-items"
    ),
    skill!(
        "Weekly review and planning",
        "productivity/weekly-review-planning"
    ),
    skill!("Inbox triage", "email/email-inbox-triage"),
    skill!(
        "Codebase inspection",
        "software-development/codebase-inspection"
    ),
    skill!(
        "Competitor news monitor",
        "research/competitor-news-monitor"
    ),
    skill!(
        "Product price monitor",
        "productivity/product-price-monitor"
    ),
];

// Adapted from Hermes agent/compaction/{attempt,stubs}.py (MIT, Nous Research).
// Filter before clipping. This is a convenience, never a guarantee of safe disclosure.
fn excerpt(text: &str) -> String {
    const LIMIT: usize = 600;
    let mut result = String::new();
    let mut count = 0;
    for line in text.lines() {
        let lower = line.to_ascii_lowercase();
        let sensitive = [
            "password",
            "api_key",
            "api-key",
            "api key",
            "authorization:",
            "bearer ",
            "ghp_",
            "gho_",
            "ghu_",
            "ghs_",
            "ghr_",
            "github_pat_",
            "sk-",
            "token=",
            "private key",
        ]
        .iter()
        .any(|key| lower.contains(key));
        let line = if sensitive { "[redacted line]" } else { line };
        for word in line.split_whitespace() {
            if count != 0 {
                if count < LIMIT {
                    result.push(' ');
                }
                count += 1;
            }
            result.extend(word.chars().take(LIMIT.saturating_sub(count)));
            count += word.chars().count();
        }
    }
    if count > LIMIT {
        let marker = |removed| format!(" … [{removed}/{count} chars omitted]");
        let keep = LIMIT - marker(count).chars().count();
        let head: String = result.chars().take(keep).collect();
        let head = head.trim_end();
        return format!("{head}{}", marker(count - head.chars().count()));
    }
    result
}

pub const HANDOVER_LIMIT: usize = 4096;

impl Session {
    /// Keep the opening exchange and a contiguous tail. Skip the old middle without
    /// scanning its contents. Only submitted messages are part of a session.
    pub fn handover(&self) -> Option<String> {
        let (exchanges, pending) = self.messages().as_chunks::<2>();
        debug_assert!(
            pending.is_empty(),
            "the simulator always replies synchronously"
        );
        let mut turns = exchanges.iter();
        let pair = |turn: &[crate::Message; 2]| {
            format!(
                "\n\nYou — {}\nSimulator — {}",
                excerpt(&turn[0].text),
                excerpt(&turn[1].text)
            )
        };
        let scope = match self.scope() {
            Scope::Private => "Private",
            Scope::Shared => "Shared demo",
        };
        let mut output = format!(
            "{scope} handover · Transcript excerpts{}",
            pair(turns.next()?)
        );
        let mut used = output.chars().count();
        let mut tail = Vec::new();
        let gap = |n: usize| {
            if n == 0 {
                String::new()
            } else {
                format!("\n\n[{n} earlier exchanges omitted]")
            }
        };
        while let Some(turn) = turns.next_back() {
            let text = pair(turn);
            used += text.chars().count();
            let omitted = turns.len();
            if used + gap(omitted).chars().count() > HANDOVER_LIMIT {
                output.push_str(&gap(omitted + 1));
                break;
            }
            tail.push(text);
        }
        for text in tail.into_iter().rev() {
            output.push_str(&text);
        }
        Some(output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_skills_have_attribution_and_only_the_body_is_inserted() {
        assert!(NOTICE.contains("Copyright (c) 2025 Nous Research"));
        for (i, skill) in SKILLS.iter().enumerate() {
            assert!(skill.source.lines().any(|l| l == "license: MIT"));
            assert!(NOTICE.contains(skill.author()));
            assert!(skill.instructions().starts_with("# "), "{}", skill.title);
            assert!(SKILLS[..i].iter().all(|s| s.title != skill.title));
        }
    }

    #[test]
    fn handover_stays_in_scope_and_never_mutates_messages() {
        let mut private = Session::default();
        let mut shared = Session::new(Scope::Shared);
        private.submit("only private");
        assert_eq!(shared.handover(), None);
        shared.submit("one\r\nAuthorization: Bearer sensitive\ntwo");
        let text = shared.handover().unwrap();
        assert!(text.starts_with("Shared demo"));
        assert!(text.contains("one [redacted line] two"));
        assert!(!text.contains("private") && !text.contains("sensitive"));
        assert!(shared.messages()[0].text.contains("sensitive"));
        shared.clear();
        assert_eq!(shared.handover(), None);
    }

    #[test]
    fn clips_unicode_after_masking_and_reports_exact_size() {
        let clipped = excerpt(&"🪴".repeat(9999));
        let (visible, marker) = clipped.split_once(" … ").unwrap();
        assert_eq!(
            marker,
            format!("[{}/9999 chars omitted]", 9999 - visible.chars().count())
        );
        assert!(clipped.chars().count() <= 600);
        assert_eq!(
            excerpt(&format!("{} ghp_123456789", "x".repeat(601))),
            "[redacted line]"
        );
    }

    #[test]
    fn preserves_opening_and_recent_complete_pairs_in_order() {
        let mut session = Session::default();
        assert_eq!(session.handover(), None);
        for n in 0..80 {
            session.submit(&format!("turn-{n:02} {}", "界".repeat(900)));
            let text = session.handover().unwrap();
            assert!(text.chars().count() <= HANDOVER_LIMIT);
            assert!(text.contains("turn-00"));
            assert!(text.contains(&format!("turn-{n:02}")));
            let pairs = text.matches("You — ").count();
            assert_eq!(pairs, text.matches("Simulator — ").count());
            if pairs < n + 1 {
                assert!(text.contains(&format!("[{} earlier exchanges omitted]", n + 1 - pairs)));
            }
        }
        let text = session.handover().unwrap();
        assert!(text.find("turn-78").unwrap() < text.find("turn-79").unwrap());
        assert!(!text.contains("turn-01"));
    }
}
