//! Local simulator. No network, credentials or filesystem access.
#[derive(Default)]
pub struct Session {
    pub turns: Vec<(&'static str, &'static str)>,
    pub shared: bool,
}

impl Session {
    pub fn run_sample(&mut self) {
        let reply = if self.shared {
            "Shared demo: desktop first. The TUI will reuse the session model."
        } else {
            "Private demo: measure scrolling and input latency before adding live agents."
        };
        self.turns.push(("You", "What comes next for Omnitrix?"));
        self.turns.push(("Simulator", reply));
    }
}

#[test]
fn switching_sessions_keeps_private_turns_out_of_shared_view() {
    let mut sessions = [Session::default(), Session { shared: true, ..Default::default() }];
    sessions[0].run_sample();
    assert!(sessions[1].turns.is_empty());
    sessions[1].run_sample();
    assert_ne!(sessions[0].turns[1], sessions[1].turns[1]);
}
