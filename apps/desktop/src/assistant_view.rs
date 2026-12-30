//! Private organizer. Actions go through the same review flow as typed requests.
use super::*;

fn action(
    label: impl Into<SharedString>,
    command: impl Into<String>,
    draft: bool,
    cx: &Context<Desktop>,
) -> impl IntoElement {
    let command = command.into();
    let id: SharedString = format!("assist-{command}").into();
    row()
        .id(id)
        .rounded_md()
        .px_2()
        .py_1()
        .gap_1()
        .cursor_pointer()
        .flex_shrink_0()
        .text_size(px(13.))
        .text_color(rgb(MINT))
        .hover(|s| s.bg(rgb(ACTIVE)))
        .child(label.into())
        .on_click(
            cx.listener(move |this, _, w, cx| this.personal_action(command.clone(), draft, w, cx)),
        )
}

fn block(title: &'static str, glyph: &'static str, color: u32) -> Div {
    div()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .rounded_lg()
        .bg(rgb(PANEL))
        .border_1()
        .border_color(rgb(LINE))
        .p_4()
        .gap_2()
        .child(
            row()
                .gap_2()
                .text_color(rgb(color))
                .child(icon(glyph))
                .child(div().font_weight(FontWeight::SEMIBOLD).child(title)),
        )
}
fn line() -> Div {
    row().gap_2().pt_2().border_t_1().border_color(rgb(LINE))
}
fn muted(label: &'static str) -> Div {
    caption(label).py_2()
}

impl Desktop {
    pub fn organizer(&self, compact: bool, cx: &Context<Self>) -> impl IntoElement {
        let b = &self.board;
        let mut inbox = block("Inbox", "\u{e715}", MINT).when(b.inbox.is_empty(), |el| {
            el.child(muted("Reminders and finished routines will arrive here."))
        });
        for [id, stamp, text] in &b.inbox {
            inbox = inbox.child(
                div()
                    .border_t_1()
                    .border_color(rgb(LINE))
                    .pt_2()
                    .child(
                        row()
                            .child(caption(stamp.clone()))
                            .child(div().flex_1())
                            .child(action("Open", format!("/message {id}"), false, cx))
                            .child(action("Mark read", format!("/dismiss {id}"), false, cx)),
                    )
                    .child(
                        div()
                            .text_size(px(14.))
                            .line_height(px(21.))
                            .child(text.clone()),
                    ),
            );
        }
        inbox = inbox.child(
            row()
                .child(action("All messages", "/inbox", false, cx))
                .when(b.unread > 0, |el| {
                    el.child(action("Mark all read", "/dismiss all", false, cx))
                }),
        );
        let mut tasks = block("Tasks", "\u{e73a}", 0xa2caff).when(b.tasks.is_empty(), |el| {
            el.child(muted("Nothing on your list yet."))
        });
        for [id, title] in &b.tasks {
            tasks = tasks.child(
                line()
                    .child(div().flex_1().child(title.clone()))
                    .child(action("Done", format!("/done {id}"), false, cx)),
            );
        }
        tasks = tasks.child(
            row()
                .child(action("+ Add task", "/todo ", true, cx))
                .child(action("Completed", "/completed", false, cx)),
        );
        let mut upcoming = block("Schedule", "\u{e823}", LILAC).when(b.jobs.is_empty(), |el| {
            el.child(muted("No upcoming reminders or routines."))
        });
        for [id, stamp, state, text] in &b.jobs {
            upcoming = upcoming.child(
                line()
                    .child(
                        div()
                            .flex_1()
                            .child(caption(format!("#{id}  ·  {stamp}  ·  {state}")))
                            .child(div().mt_1().child(text.clone())),
                    )
                    .when(state == "active", |e| {
                        e.child(action("Pause", format!("/pause {id}"), false, cx))
                    })
                    .when(state == "paused", |e| {
                        e.child(action("Resume", format!("/resume {id}"), false, cx))
                    })
                    .child(action("Cancel", format!("/cancel {id}"), false, cx)),
            );
        }
        upcoming = upcoming.child(
            row()
                .flex_wrap()
                .child(action("+ Reminder", "/remind in 15m | ", true, cx))
                .child(action("+ Routine", "/schedule weekdays 09:00 | ", true, cx))
                .child(action("All jobs", "/jobs", false, cx)),
        );
        let mut skills = block("My skills", "\u{e8f1}", LILAC).when(b.skills.is_empty(), |el| {
            el.child(muted("Save a prompt and reuse it with new input."))
        });
        for name in &b.skills {
            skills = skills.child(
                line()
                    .child(div().flex_1().truncate().child(name.clone()))
                    .child(action("Use", format!("/use {name} "), true, cx)),
            );
        }
        skills = skills.child(
            row()
                .child(action("+ Save skill", "/skill-save ", true, cx))
                .child(action("Library", "/skills", false, cx)),
        );
        let mut tools = block("Integrations", "\u{e71b}", 0xf0bf7e);
        for (label, command, draft) in [
            ("Browse a page", "/browse ", true),
            ("Read RSS or Atom", "/feed ", true),
            ("Calendar · this week", "/agenda", false),
            ("Create calendar event", "/event ", true),
            ("Draft email", "/draft ", true),
            ("Find notes", "/notes ", true),
        ] {
            tools = tools.child(line().child(action(label, command, draft, cx)));
        }
        let col = || {
            div()
                .flex()
                .flex_col()
                .min_w_0()
                .gap_3()
                .when(compact, |el| el.w_full().flex_shrink_0())
                .when(!compact, |el| el.flex_1())
        };
        let content = div()
            .w_full()
            .max_w(px(900.))
            .gap_4()
            .flex()
            .flex_col()
            .py_5()
            .child(
                row()
                    .gap_2()
                    .child(mark(23.))
                    .child(
                        div()
                            .text_size(px(24.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Personal assistant"),
                    )
                    .child(div().flex_1())
                    .child(
                        row()
                            .id("back-chat")
                            .cursor_pointer()
                            .gap_2()
                            .child(caption("Back"))
                            .child(key("Esc"))
                            .on_click(cx.listener(|this, _, w, cx| {
                                this.execute(Command::Assistant, w, cx)
                            })),
                    ),
            )
            .child(caption(
                "Local time  ·  Runs while Omnitrix is open. Missed jobs catch up on return.",
            ))
            .when_some(self.warning.clone(), |el, w| {
                el.child(caption(w).text_color(rgb(0xffb68b)))
            })
            .child(
                div()
                    .flex()
                    .gap_3()
                    .items_start()
                    .when(compact, |el| el.flex_col())
                    .child(col().child(inbox).child(upcoming).child(tasks))
                    .child(col().child(tools).child(skills)),
            );
        div()
            .id("assistant-home")
            .flex_1()
            .min_w_0()
            .h_full()
            .overflow_y_scroll()
            .track_focus(&self.assistant_focus)
            .px_5()
            .child(div().w_full().flex().justify_center().child(content))
    }
}
