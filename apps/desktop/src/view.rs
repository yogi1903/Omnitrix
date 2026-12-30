#[path = "assistant_view.rs"]
mod assistant_view;
use gpui::Focusable;
use gpui::{
    canvas, div, list, point, prelude::*, px, rgb, rgba, App, Context, Div, FontWeight,
    MouseButton, PathBuilder, SharedString, Window,
};
use gpui_component::input::Input;
use omni_session::{Message, Speaker, RECALL_PROMPT, SAMPLE, TIME_PROMPT};

use crate::workspace::{Command, Desktop, Review, ReviewKind};
use omni_session::hermes::SKILLS;

pub const CANVAS: u32 = 0x101419;
pub const TEXT: u32 = 0xe9eef3;
const RAIL: u32 = 0x151b21;
const PANEL: u32 = 0x1b222b;
const LINE: u32 = 0x2b343e;
const HOVER: u32 = 0x232d36;
const MUTED: u32 = 0xa0afbe;
const MINT: u32 = 0x79e2c1;
const ACTIVE: u32 = 0x1c3834;
const LILAC: u32 = 0xc2afff;
const WIDTH: f32 = 744.;

fn row() -> Div {
    div().flex().items_center()
}

fn caption(text: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(12.))
        .text_color(rgb(MUTED))
        .child(text.into())
}

fn key(text: impl Into<SharedString>) -> Div {
    caption(text)
        .text_size(px(11.))
        .border_1()
        .border_color(rgb(0x394551))
        .px_1()
        .rounded_sm()
        .flex_shrink_0()
}

// Use the Windows 11 symbol font for controls. No runtime asset downloads.
fn icon(glyph: &'static str) -> Div {
    div()
        .flex_shrink_0()
        .font_family("Segoe Fluent Icons")
        .text_size(px(15.))
        .child(glyph)
}

fn scope_icon(shared: bool) -> Div {
    icon(if shared { "\u{e716}" } else { "\u{e72e}" })
}

fn mark(side: f32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let at = |x: f32, y: f32| bounds.origin + point(px(x * side), px(y * side));
            let outer = [
                (0.50, 0.),
                (0.94, 0.25),
                (0.94, 0.75),
                (0.5, 1.),
                (0.06, 0.75),
                (0.06, 0.25),
            ];
            let inner = [
                (0.50, 0.25),
                (0.72, 0.375),
                (0.72, 0.625),
                (0.5, 0.75),
                (0.28, 0.625),
                (0.28, 0.375),
            ];
            for (i, color) in [0x94f6d4, MINT, 0x41bd9b, 0x2d927f, 0x58cdb0, 0xb0ffe3]
                .into_iter()
                .enumerate()
            {
                let next = (i + 1) % 6;
                let mut path = PathBuilder::fill();
                path.move_to(at(outer[i].0, outer[i].1));
                for (x, y) in [outer[next], inner[next], inner[i]] {
                    path.line_to(at(x, y));
                }
                path.close();
                if let Ok(path) = path.build() {
                    window.paint_path(path, rgb(color));
                }
            }
        },
    )
    .size(px(side))
    .flex_shrink_0()
}

fn safe_markdown(raw: &str) -> bool {
    use markdown::mdast::Node;
    fn safe(node: &Node) -> bool {
        match node {
            Node::Html(_) | Node::Image(_) | Node::ImageReference(_) | Node::Definition(_) => false,
            Node::Link(link) if !link.url.starts_with("https://") => false,
            _ => node
                .children()
                .is_none_or(|children| children.iter().all(safe)),
        }
    }
    markdown::to_mdast(raw, &markdown::ParseOptions::gfm()).is_ok_and(|doc| safe(&doc))
}

fn diff_lines(raw: &str) -> Div {
    let mut block = div()
        .w_full()
        .bg(rgb(CANVAS))
        .font_family("Consolas")
        .text_size(px(13.))
        .line_height(px(20.));
    for line in raw.lines() {
        let (fg, bg) =
            if line.starts_with("+++") || line.starts_with("---") || line.starts_with("@@") {
                (LILAC, 0x242339)
            } else if line.starts_with('+') {
                (MINT, 0x183731)
            } else if line.starts_with('-') {
                (0xffb8b5, 0x402428)
            } else {
                (TEXT, CANVAS)
            };
        block = block.child(
            div()
                .w_full()
                .px_2()
                .bg(rgb(bg))
                .text_color(rgb(fg))
                .child(line.to_owned()),
        );
    }
    block
}

fn message(
    item: &Message,
    index: usize,
    chat: usize,
    streaming: bool,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let raw = SharedString::new(item.text.clone());
    let mut body = div().mt_1().pl_6().text_size(px(16.)).line_height(px(25.));
    if item.speaker == Speaker::Hermes && !streaming {
        if let Some(diff) = raw.split_once('\n').and_then(|(prefix, text)| {
            let fence = prefix.strip_suffix("diff")?;
            if fence.len() < 3 || !fence.chars().all(|c| c == '~') {
                return None;
            }
            text.strip_suffix(fence)?.strip_suffix('\n')
        }) {
            body = body.child(diff_lines(diff));
        } else if safe_markdown(&raw) {
            let id: SharedString = format!("answer-{chat}-{index}").into();
            body = body.child(
                gpui_component::text::TextView::markdown(id, raw, window, cx)
                    .scrollable(false)
                    .selectable(true)
                    .w_full(),
            );
        } else {
            body = body.child(raw);
        }
    } else {
        body = body.child(raw);
    }

    let mut timeline = div()
        .ml_6()
        .my_1()
        .px_3()
        .py_2()
        .rounded_md()
        .bg(rgb(PANEL))
        .border_1()
        .border_color(rgb(LINE))
        .id(("timeline", index))
        .max_h(px(144.))
        .overflow_y_scroll();
    let skip = if streaming {
        item.activity.len().saturating_sub(4)
    } else {
        0
    };
    for step in item.activity.iter().skip(skip) {
        let color = if step.contains("Failed ·") {
            0xffab99
        } else if step.contains("Waiting for") {
            0xe8bf83
        } else {
            MINT
        };
        timeline = timeline.child(
            row()
                .py_1()
                .gap_2()
                .child(div().size(px(5.)).rounded_full().bg(rgb(color)))
                .child(
                    caption(step.clone())
                        .font_family("Consolas")
                        .text_color(rgb(0xb8c6d3)),
                ),
        );
    }
    let copy = item.text.clone();
    let user = item.speaker == Speaker::You;
    let (name, color) = if user {
        ("You", TEXT)
    } else {
        (
            if item.speaker == Speaker::Hermes {
                "Hermes"
            } else {
                "Status"
            },
            MINT,
        )
    };
    div()
        .w_full()
        .py_3()
        .px_2()
        .child(
            row()
                .gap_2()
                .text_color(rgb(color))
                .font_weight(FontWeight::SEMIBOLD)
                .when_else(
                    user,
                    |el| el.child(icon("\u{e77b}")),
                    |el| el.child(mark(16.)),
                )
                .child(name)
                .child(div().flex_1())
                .child(
                    caption("Copy")
                        .id(("copy", index))
                        .cursor_pointer()
                        .hover(|s| s.text_color(rgb(MINT)))
                        .on_click(move |_, _, cx| {
                            cx.write_to_clipboard(gpui::ClipboardItem::new_string(copy.to_string()))
                        }),
                ),
        )
        .when(!item.activity.is_empty(), |el| el.child(timeline))
        .child(body)
}

impl Desktop {
    pub fn rail(&self, cx: &Context<Self>) -> Div {
        let mut entries = div()
            .id("chats")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.rail_scroll);
        for (index, chat) in self.chats.iter().enumerate() {
            let active = index == self.active;
            entries = entries.child(
                row()
                    .id(("chat", index))
                    .h(px(39.))
                    .gap_3()
                    .px_3()
                    .mb_1()
                    .rounded_md()
                    .cursor_pointer()
                    .when_else(
                        active,
                        |el| el.bg(rgb(ACTIVE)).text_color(rgb(MINT)),
                        |el| el.hover(|s| s.bg(rgb(HOVER))),
                    )
                    .child(scope_icon(chat.shared()))
                    .child(div().flex_1().truncate().child(chat.title.clone()))
                    .when(index < 9, |el| {
                        el.child(caption(format!("Alt+{}", index + 1)).text_size(px(11.)))
                    })
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.execute(Command::Switch(index), window, cx)
                    })),
            );
        }
        div()
            .flex()
            .flex_col()
            .w(px(246.))
            .flex_shrink_0()
            .bg(rgb(RAIL))
            .border_r_1()
            .border_color(rgb(LINE))
            .px_3()
            .child(
                row()
                    .h(px(68.))
                    .gap_2()
                    .px_2()
                    .text_size(px(19.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(mark(26.))
                    .child("Omnitrix"),
            )
            .child(
                row()
                    .id("new")
                    .gap_3()
                    .px_3()
                    .h(px(40.))
                    .rounded_md()
                    .border_1()
                    .border_color(rgb(0x34414b))
                    .cursor_pointer()
                    .bg(rgb(PANEL))
                    .hover(|s| s.bg(rgb(HOVER)))
                    .child(icon("\u{e710}"))
                    .child(div().flex_1().child("New private chat"))
                    .child(key("Ctrl+N"))
                    .on_click(cx.listener(|this, _, w, cx| this.execute(Command::New, w, cx))),
            )
            .child(
                row()
                    .id("assistant")
                    .gap_3()
                    .mt_1()
                    .px_3()
                    .h(px(40.))
                    .rounded_md()
                    .cursor_pointer()
                    .when(self.assistant, |el| {
                        el.bg(rgb(ACTIVE)).text_color(rgb(MINT))
                    })
                    .hover(|s| s.bg(rgb(HOVER)))
                    .child(icon("\u{e823}"))
                    .child(div().flex_1().child("Assistant"))
                    .when_else(
                        self.board.unread > 0,
                        |el| el.child(key(self.board.unread.to_string()).text_color(rgb(MINT))),
                        |el| el.child(key("Ctrl+I")),
                    )
                    .on_click(
                        cx.listener(|this, _, w, cx| this.execute(Command::Assistant, w, cx)),
                    ),
            )
            .child(
                row()
                    .id("search")
                    .gap_3()
                    .mt_1()
                    .px_3()
                    .h(px(40.))
                    .rounded_md()
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(HOVER)))
                    .child(icon("\u{e721}"))
                    .child(div().flex_1().child("Search & commands"))
                    .child(key("Ctrl+K"))
                    .on_click(cx.listener(|this, _, w, cx| this.show_palette(true, w, cx))),
            )
            .child(
                row()
                    .id("skills")
                    .gap_3()
                    .px_3()
                    .h(px(40.))
                    .rounded_md()
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(HOVER)))
                    .child(icon("\u{e8f1}"))
                    .child(div().flex_1().child("Hermes skills"))
                    .child(key("Ctrl+J"))
                    .on_click(cx.listener(|this, _, w, cx| this.browse_skills(w, cx))),
            )
            .child(
                row()
                    .id("open-project")
                    .gap_3()
                    .px_3()
                    .h(px(40.))
                    .rounded_md()
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(HOVER)))
                    .child(icon("\u{e838}"))
                    .child(div().flex_1().child("Open project"))
                    .child(key("Ctrl+O"))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.execute(Command::OpenProject, window, cx)
                    })),
            )
            .child(
                caption("CHATS")
                    .mt_6()
                    .px_3()
                    .mb_2()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(px(11.)),
            )
            .child(entries)
            .child(
                row()
                    .gap_2()
                    .border_t_1()
                    .border_color(rgb(LINE))
                    .px_2()
                    .py_4()
                    .child(icon("\u{e7f4}").text_color(rgb(MUTED)))
                    .child(caption("Local chats  ·  Saved on this PC")),
            )
    }

    pub fn header(&self, rail: bool, compact: bool, cx: &Context<Self>) -> Div {
        let chat = self.chat();
        let (scope, color) = if chat.shared() {
            ("Shared demo", LILAC)
        } else {
            ("Private", MINT)
        };
        row()
            .h(px(60.))
            .flex_shrink_0()
            .px_5()
            .gap_3()
            .border_b_1()
            .border_color(rgb(LINE))
            .when(!rail, |el| {
                el.child(
                    row()
                        .id("open")
                        .p_2()
                        .rounded_md()
                        .gap_2()
                        .cursor_pointer()
                        .hover(|s| s.bg(rgb(HOVER)))
                        .child(icon("\u{e700}"))
                        .child(key("Ctrl+K"))
                        .on_click(cx.listener(|this, _, w, cx| this.show_palette(true, w, cx))),
                )
            })
            .child(
                div()
                    .truncate()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(px(16.))
                    .child(div().truncate().child(chat.title.clone()))
                    .when(compact, |el| {
                        el.child(caption("Local user  /  This PC").font_weight(FontWeight::NORMAL))
                    }),
            )
            .child(
                row()
                    .gap_1()
                    .text_size(px(12.))
                    .text_color(rgb(color))
                    .flex_shrink_0()
                    .child(scope_icon(chat.shared()).text_size(px(12.)))
                    .child(scope),
            )
            .child(div().flex_1())
            .when(self.board.unread > 0 || !rail, |el| {
                el.child(
                    row()
                        .id("assistant-badge")
                        .gap_1()
                        .px_2()
                        .py_1()
                        .mr_2()
                        .rounded_md()
                        .bg(rgb(ACTIVE))
                        .cursor_pointer()
                        .child(icon("\u{e715}").text_color(rgb(MINT)))
                        .child(
                            caption(if self.board.unread == 0 {
                                "Ctrl+I".into()
                            } else {
                                format!("{} new", self.board.unread)
                            })
                            .text_color(rgb(MINT)),
                        )
                        .on_click(
                            cx.listener(|this, _, w, cx| this.execute(Command::Assistant, w, cx)),
                        ),
                )
            })
            .child(
                row()
                    .flex_shrink_0()
                    .gap_2()
                    .when(!compact, |el| {
                        el.child(
                            caption(
                                chat.session
                                    .workspace
                                    .as_deref()
                                    .and_then(|p| std::path::Path::new(p).file_name())
                                    .map(|s| s.to_string_lossy().into_owned())
                                    .unwrap_or_else(|| "Local user   /   This PC".into()),
                            )
                            .max_w(px(175.))
                            .truncate(),
                        )
                        .child(div().mx_1().h_3().w(px(1.)).bg(rgb(LINE)))
                    })
                    .child(div().size(px(6.)).rounded_full().bg(rgb(0xefbd7c)))
                    .child(caption(if chat.session.workspace.is_some() {
                        match chat.mode.as_str() {
                            "trusted" => "Auto edits",
                            "ask" => "Ask to edit",
                            "read-only" => "Read only",
                            _ => "Review all",
                        }
                    } else {
                        "Local"
                    })),
            )
    }

    fn welcome(&self, window: &Window, cx: &Context<Self>) -> Div {
        let shared = self.chat().shared();
        // Leave room for all five composer rows even at the minimum window height.
        let short = window.viewport_size().height < px(640.);
        let compact = window.viewport_size().height < px(510.);
        let project = self.chat().session.workspace.is_some();
        let title = if project {
            "Explore your project"
        } else if shared {
            "Try a project handover"
        } else {
            "Start a private conversation"
        };
        let detail = if project {
            "Ctrl+K for permissions, edits and undo. Builds use an offline copy."
        } else if shared {
            "Shared demo only. Nobody else receives messages."
        } else {
            "Chats stay on this PC. Hindsight memory requires approval."
        };
        let mut examples = div()
            .w_full()
            .max_w(px(432.))
            .flex()
            .flex_col()
            .gap(if compact { px(4.) } else { px(8.) })
            .when(!short, |el| el.mt_5());
        for (i, (glyph, color, prompt)) in if project {
            [
                ("\u{e838}", MINT, "/symbols"),
                ("\u{e943}", LILAC, "/diff"),
                ("\u{e756}", 0x95c8fa, "/build ls -la"),
            ]
        } else {
            [
                ("\u{e768}", MINT, SAMPLE),
                ("\u{e72e}", LILAC, TIME_PROMPT),
                ("\u{e765}", 0x95c8fa, RECALL_PROMPT),
            ]
        }
        .into_iter()
        .enumerate()
        {
            examples = examples.child(
                row()
                    .id(("sample", i))
                    .h(if compact { px(31.) } else { px(44.) })
                    .px_4()
                    .gap_3()
                    .rounded_lg()
                    .bg(rgb(RAIL))
                    .border_1()
                    .border_color(rgb(LINE))
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(HOVER)).border_color(rgb(0x435261)))
                    .child(icon(glyph).text_color(rgb(color)))
                    .child(div().flex_1().child(prompt))
                    .child(icon("\u{e72a}").text_color(rgb(MUTED)).text_size(px(12.)))
                    .on_click(cx.listener(move |this, _, w, cx| {
                        this.execute(Command::Example(prompt), w, cx)
                    })),
            );
        }
        div()
            .flex_1()
            .min_h_0()
            .w_full()
            .flex()
            .flex_col()
            .justify_center()
            .items_center()
            .when(!short, |el| {
                el.child(mark(50.))
                    .child(
                        div()
                            .mt_4()
                            .text_size(px(26.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(title),
                    )
                    .child(caption(detail).mt_1().text_size(px(14.)))
            })
            .child(examples)
    }

    pub fn transcript(&self, window: &Window, cx: &Context<Self>) -> Div {
        if self.chat().session.messages().is_empty() {
            return self.welcome(window, cx);
        }
        let desktop = cx.entity();
        let index = self.active;
        let transcript = list(
            self.chat().transcript.clone(),
            move |i, window, cx: &mut App| {
                let d = desktop.read(cx);
                let items = d.chats[index].session.messages();
                let streaming = d.run.is_some() && i + 1 == items.len();
                let msg = Message {
                    speaker: items[i].speaker,
                    text: items[i].text.clone(),
                    activity: items[i].activity.clone(),
                };
                message(&msg, i, index, streaming, window, cx).into_any_element()
            },
        )
        .flex_1()
        .min_h_0()
        .w_full();
        div()
            .w_full()
            .max_w(px(WIDTH))
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .py_3()
            .child(transcript)
    }

    pub fn composer(&self, window: &Window, cx: &Context<Self>) -> Div {
        let draft = &self.chat().draft;
        let hint = match draft
            .read(cx)
            .value()
            .split_whitespace()
            .next()
            .unwrap_or_default()
        {
            "/remind" => Some(
                "When | message   ·   in 15m, tomorrow 09:00, weekdays 08:30 or YYYY-MM-DD HH:MM",
            ),
            "/schedule" => Some("When | prompt   ·   Local Hermes, no tools or previous chats"),
            "/draft" => {
                Some("Email address | subject | body   ·   Saved locally as an unsent .eml")
            }
            "/event" => Some("YYYY-MM-DD HH:MM | duration in minutes | event title"),
            "/skill-save" => {
                Some("short-name | instructions   ·   Include {{input}} to accept text")
            }
            "/use" => Some("skill-name followed by your input   ·   Review before running"),
            "/browse" => {
                Some("Public HTTPS URL   ·   Shift+Enter for actions like read h1 or links")
            }
            "/feed" => Some("Public HTTPS address of an RSS or Atom feed"),
            _ => None,
        };
        let focused = draft.focus_handle(cx).is_focused(window);
        let border = if focused { 0x498e81 } else { LINE };
        let controls = row()
            .gap_2()
            .mt_2()
            .px_1()
            .child(icon("\u{e7f4}").text_color(rgb(MUTED)))
            .when(
                window.viewport_size().width >= px(580.)
                    || self.chat().session.messages().is_empty(),
                |el| {
                    el.child(
                        caption(
                            self.run
                                .as_ref()
                                .map(|r| r.status.as_str())
                                .unwrap_or("Hermes · Qwen4")
                                .to_owned(),
                        )
                        .truncate(),
                    )
                },
            )
            .child(div().flex_1())
            .when(
                self.run.is_none() && !self.chat().session.messages().is_empty(),
                |el| {
                    el.child(
                        row()
                            .id("handover")
                            .gap_2()
                            .p_2()
                            .rounded_md()
                            .cursor_pointer()
                            .hover(|s| s.bg(rgb(HOVER)))
                            .child(caption("Handover"))
                            .child(key("Ctrl+H"))
                            .on_click(cx.listener(|this, _, w, cx| {
                                this.execute(Command::Review(ReviewKind::Handover), w, cx)
                            })),
                    )
                    .child(
                        row()
                            .id("clear")
                            .gap_2()
                            .cursor_pointer()
                            .p_2()
                            .rounded_md()
                            .hover(|s| s.bg(rgb(HOVER)))
                            .text_color(rgb(MUTED))
                            .child(icon("\u{e74d}").text_size(px(13.)))
                            .child(caption("Clear chat"))
                            .on_click(
                                cx.listener(|this, _, w, cx| this.execute(Command::Clear, w, cx)),
                            ),
                    )
                },
            )
            .child(
                row()
                    .id("send")
                    .gap_2()
                    .px_3()
                    .h(px(32.))
                    .rounded_md()
                    .bg(rgb(MINT))
                    .text_color(rgb(0x0c2b25))
                    .font_weight(FontWeight::SEMIBOLD)
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(0xa4f5da)))
                    .child(if self.run.is_some() { "Stop" } else { "Send" })
                    .child(icon("\u{e74a}").text_size(px(12.)))
                    .on_click(cx.listener(|this, _, w, cx| {
                        if this.run.is_some() {
                            this.stop(cx)
                        } else {
                            this.send(w, cx)
                        }
                    })),
            );
        div()
            .w_full()
            .max_w(px(WIDTH))
            .flex_shrink_0()
            .pb_4()
            .when_some(hint, |el, note| {
                el.child(caption(note).mb_2().text_color(rgb(MINT)))
            })
            .when_some(self.warning.clone(), |el, msg| {
                el.child(caption(msg).text_color(rgb(0xffb68b)))
            })
            .child(
                div()
                    .bg(rgb(PANEL))
                    .rounded_xl()
                    .p_3()
                    .border_1()
                    .border_color(rgb(border))
                    .child(
                        Input::new(draft)
                            .appearance(false)
                            .w_full()
                            .text_size(px(16.)),
                    )
                    .child(controls),
            )
            .child(
                row()
                    .justify_center()
                    .mt_2()
                    .gap_2()
                    .child(key("Enter"))
                    .child(caption("Send"))
                    .child(key("Shift+Enter").ml_2())
                    .child(caption("New line")),
            )
    }

    pub fn pending(&self) -> Option<&crate::bridge::Event> {
        self.run.as_ref()?.approval.as_ref()
    }
    pub fn approval_panel(&self, request: &crate::bridge::Event, cx: &Context<Self>) -> Div {
        let ticket = request.ticket.clone();
        let permission = request.name == "permissions";
        let chat = &self.chats[self.run.as_ref().unwrap().chat];
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .p_5()
            .key_context("Approval")
            .track_focus(&self.approval_focus)
            .child(
                div()
                    .w_full()
                    .max_w(px(820.))
                    .bg(rgb(PANEL))
                    .border_1()
                    .border_color(rgb(LINE))
                    .rounded_xl()
                    .p_5()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(caption(format!("TOOL REQUEST   /   {}", chat.title)).truncate())
                    .child(
                        div()
                            .text_size(px(19.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(match request.name.as_str() {
                                "permissions" => "Change project permissions?".into(),
                                "done" => "Complete this task?".into(),
                                "reopen" => "Reopen this task?".into(),
                                "dismiss" => "Mark as read?".into(),
                                "schedule" => "Schedule this offline prompt?".into(),
                                "remind" => "Set this reminder?".into(),
                                "pause" => "Pause this schedule?".into(),
                                "resume" => "Resume this schedule?".into(),
                                "cancel" => "Cancel this schedule?".into(),
                                "browse" => "Run this browser workflow?".into(),
                                "draft" => "Save this unsent draft?".into(),
                                "event" => "Save this calendar event?".into(),
                                "todo" => "Add this task?".into(),
                                "skill-save" => "Save this personal skill?".into(),
                                "skill-delete" => "Remove this personal skill?".into(),
                                "use" => "Run this saved prompt?".into(),
                                _ => format!("Allow {}?", request.name.replace('_', " ")),
                            }),
                    )
                    .child(
                        div()
                            .id("arguments")
                            .overflow_y_scroll()
                            .p_3()
                            .rounded_md()
                            .bg(rgb(CANVAS))
                            .max_h(px(240.))
                            .child(diff_lines(&request.details)),
                    )
                    .child(caption(if permission {
                        "Applies to this chat until you change modes, disconnect or restart."
                    } else if matches!(request.name.as_str(), "schedule" | "remind") {
                        "This saves the schedule until completion or cancellation."
                    } else {
                        "Only this call will run. The request expires in two minutes."
                    }))
                    .child(
                        row()
                            .gap_2()
                            .child(
                                row()
                                    .id("deny")
                                    .cursor_pointer()
                                    .p_2()
                                    .rounded_md()
                                    .bg(rgb(HOVER))
                                    .gap_2()
                                    .child("Deny")
                                    .child(key("Esc"))
                                    .on_click(cx.listener(|this, _, _, cx| this.decide(false, cx))),
                            )
                            .child(div().flex_1())
                            .child(key("Ctrl+Y"))
                            .child(
                                row()
                                    .id("allow")
                                    .cursor_pointer()
                                    .p_2()
                                    .rounded_md()
                                    .bg(rgb(MINT))
                                    .text_color(rgb(CANVAS))
                                    .child(if permission {
                                        "Change mode"
                                    } else if matches!(request.name.as_str(), "schedule" | "remind")
                                    {
                                        "Save schedule"
                                    } else {
                                        "Allow once"
                                    })
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        if this.pending().is_some_and(|r| r.ticket == ticket) {
                                            this.decide(true, cx)
                                        }
                                    })),
                            ),
                    ),
            )
    }

    pub fn review_panel(&self, review: &Review, cx: &Context<Self>) -> Div {
        let (title, note, action) = match review.kind {
            ReviewKind::Skill(i) => (SKILLS[i].title, "Edit the instructions before inserting. No tools will run.", "Insert in draft"),
            ReviewKind::Handover => ("Review handover", "Check for sensitive details. Opens an unsent draft in a new chat with the same scope.", "Create draft"),
            ReviewKind::Licence => ("Open-source credits", "Omnitrix  ·  Third-party notices", ""),
        };
        let licence = review.kind == ReviewKind::Licence;
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .p_5()
            .child(
                div()
                    .size_full()
                    .max_w(px(WIDTH))
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        row()
                            .gap_2()
                            .child(mark(22.))
                            .child(
                                div()
                                    .flex_1()
                                    .truncate()
                                    .text_size(px(18.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(title),
                            )
                            .when(!licence, |el| {
                                el.child(scope_icon(self.chat().shared())).child(caption(
                                    if self.chat().shared() {
                                        "Shared demo"
                                    } else {
                                        "Private"
                                    },
                                ))
                            }),
                    )
                    .child(caption(match review.kind {
                        ReviewKind::Skill(i) => {
                            format!("{}  ·  MIT   /   {note}", SKILLS[i].author())
                        }
                        _ => note.to_owned(),
                    }))
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .p_4()
                            .bg(rgb(PANEL))
                            .rounded_xl()
                            .border_1()
                            .border_color(rgb(LINE))
                            .child(
                                Input::new(&review.editor)
                                    .disabled(licence)
                                    .appearance(false)
                                    .size_full()
                                    .text_size(px(15.)),
                            ),
                    )
                    .child(
                        row()
                            .gap_2()
                            .child(
                                row()
                                    .id("cancel")
                                    .gap_2()
                                    .p_2()
                                    .rounded_md()
                                    .cursor_pointer()
                                    .hover(|s| s.bg(rgb(HOVER)))
                                    .child(if licence { "Close" } else { "Cancel" })
                                    .child(key("Esc"))
                                    .on_click(cx.listener(|this, _, w, cx| {
                                        this.finish_review(false, w, cx)
                                    })),
                            )
                            .child(div().flex_1())
                            .when(!licence, |el| {
                                el.child(key("Ctrl+Enter")).child(
                                    row()
                                        .id("apply")
                                        .px_3()
                                        .py_2()
                                        .bg(rgb(MINT))
                                        .text_color(rgb(CANVAS))
                                        .rounded_md()
                                        .cursor_pointer()
                                        .hover(|s| s.bg(rgb(0xa4f5da)))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child(action)
                                        .on_click(cx.listener(|this, _, w, cx| {
                                            this.finish_review(true, w, cx)
                                        })),
                                )
                            }),
                    ),
            )
    }

    pub fn command_palette(&self, cx: &Context<Self>) -> Div {
        let mut results = div()
            .id("results")
            .max_h(px(260.))
            .overflow_y_scroll()
            .track_scroll(&self.results_scroll);
        let choices = self.choices(cx);
        if choices.is_empty() {
            results = results.child(caption("No matching chat or command").p_4());
        }
        for (i, choice) in choices.into_iter().enumerate() {
            let command = choice.command;
            let symbol = match command {
                Command::Switch(index) => scope_icon(self.chats[index].shared()),
                Command::New => icon("\u{e710}"),
                Command::OpenProject | Command::Detach => icon("\u{e838}"),
                Command::Copy | Command::Insert(_) => icon("\u{e8c8}"),
                Command::Example(_) => icon("\u{e768}"),
                Command::Clear | Command::ConfirmClear => icon("\u{e74d}"),
                Command::Review(ReviewKind::Handover) => icon("\u{e8de}"),
                Command::Assistant => icon("\u{e823}"),
                Command::SavedSkill(_) | Command::Review(_) => icon("\u{e8f1}"),
            };
            results = results.child(
                row()
                    .id(("choice", i))
                    .px_3()
                    .gap_3()
                    .h(px(38.))
                    .rounded_md()
                    .cursor_pointer()
                    .when(i == self.selected, |el| {
                        el.bg(rgb(ACTIVE)).text_color(rgb(MINT))
                    })
                    .hover(|s| s.bg(rgb(HOVER)))
                    .child(symbol)
                    .child(div().flex_1().truncate().child(choice.title))
                    .child(caption(choice.hint))
                    .on_click(cx.listener(move |this, _, w, cx| this.execute(command, w, cx))),
            );
        }
        div()
            .absolute()
            .inset_0()
            .occlude()
            .bg(rgba(0x050810aa))
            .flex()
            .flex_col()
            .items_center()
            .pt_10()
            .px_5()
            .child(
                div()
                    .w_full()
                    .max_w(px(500.))
                    .rounded_xl()
                    .bg(rgb(PANEL))
                    .p_2()
                    .shadow_lg()
                    .border_1()
                    .border_color(rgb(0x42525d))
                    .on_mouse_down_out(
                        cx.listener(|this, _, w, cx| this.show_palette(false, w, cx)),
                    )
                    .child(
                        row()
                            .gap_2()
                            .px_3()
                            .py_2()
                            .mb_1()
                            .border_b_1()
                            .border_color(rgb(LINE))
                            .child(icon("\u{e721}"))
                            .child(
                                div()
                                    .flex_1()
                                    .child(Input::new(&self.search).appearance(false)),
                            )
                            .child(key("Esc").on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, w, cx| this.show_palette(false, w, cx)),
                            )),
                    )
                    .child(results)
                    .child(
                        caption("↑ ↓   Navigate        Enter   Select        Esc   Close")
                            .px_3()
                            .pt_2()
                            .pb_1(),
                    ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn markdown_disallows_automatic_loads_and_unsafe_targets() {
        assert!(safe_markdown(
            "# Header\n\n**bold**\n\n```rust\nlet x=1;\n```"
        ));
        assert!(!safe_markdown("![remote](https://example.org/img.png)"));
        assert!(!safe_markdown("<img src='file:///C:/private'>"));
        assert!(!safe_markdown("[link](file:///C:/secret)"));
    }
}
