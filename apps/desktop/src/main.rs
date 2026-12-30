#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use gpui::{div, prelude::*, rgb, App, Application, Context, Window, WindowOptions};
use omni_session::Session;

struct Desktop {
    sessions: [Session; 2],
    active: usize,
}

impl Render for Desktop {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let session = &self.sessions[self.active];
        let mut rail = div().flex().flex_col().w_64().p_5().gap_3()
            .bg(rgb(0x141c24)).child(div().text_lg().child("Omnitrix"));
        for (index, name) in ["Private notes", "Shared project"].into_iter().enumerate() {
            rail = rail.child(div().id(name).rounded_md().p_3().cursor_pointer()
                .bg(rgb(if index == self.active { 0x254643 } else { 0x19232d }))
                .child(name).on_click(cx.listener(move |this, _, _, cx| {
                    this.active = index;
                    cx.notify();
                })));
        }
        let mut transcript = div().id(("turns", self.active)).flex_1().overflow_y_scroll();
        if session.turns.is_empty() {
            transcript = transcript.child(div().py_6().text_xl().child("Try a project handover"));
        }
        for &(speaker, text) in &session.turns {
            transcript = transcript.child(div().py_3()
                .child(div().text_sm().text_color(rgb(0x7ddcc2)).child(speaker))
                .child(div().mt_2().child(text)));
        }
        div().size_full().flex().bg(rgb(0x0d131a)).text_color(rgb(0xe4edf4))
            .child(rail)
            .child(div().flex_1().flex().flex_col().gap_4().p_6()
                .child(if session.shared { "Shared project  /  Offline simulation" }
                       else { "Private notes  /  Offline simulation" })
                .child(transcript)
                .child(div().id("sample").cursor_pointer().rounded_md().p_4()
                    .bg(rgb(0x80dfc3)).text_color(rgb(0x09251e))
                    .child(if session.turns.is_empty() { "Run sample conversation" } else { "Clear this conversation" })
                    .on_click(cx.listener(|this, _, _, cx| {
                        let current = &mut this.sessions[this.active];
                        if current.turns.is_empty() {
                            current.run_sample();
                        } else {
                            current.turns.clear();
                        }
                        cx.notify();
                    }))))
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        cx.open_window(WindowOptions::default(), |_, cx| {
            cx.new(|_| Desktop {
                sessions: [Session::default(), Session { shared: true, ..Default::default() }],
                active: 0,
            })
        }).expect("Could not open Omnitrix");
        cx.activate(true);
    });
}
