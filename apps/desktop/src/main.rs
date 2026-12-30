#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod bridge;
mod storage;
mod view;
mod workspace;

use gpui::{
    actions, div, prelude::*, px, rgb, size, App, Application, Bounds, Context, Focusable,
    KeyBinding, KeyDownEvent, Window, WindowBounds, WindowOptions,
};
use gpui_component::{input, Root, Theme, ThemeMode};
use workspace::{Command, Desktop, ReviewKind};

actions!(
    omnitrix,
    [
        NewChat,
        Commands,
        Skills,
        Handover,
        ApplyDraft,
        AllowOnce,
        DenyOnce,
        Stop,
        Assistant,
        OpenProject
    ]
);

impl Desktop {
    fn enter(&mut self, action: &input::Enter, window: &mut Window, cx: &mut Context<Self>) {
        if self.pending().is_some() || self.assistant {
            cx.stop_propagation();
            return;
        }
        if self.palette {
            cx.stop_propagation();
            if let Some(choice) = self.choices(cx).get(self.selected) {
                self.execute(choice.command, window, cx);
            }
        } else if self.review.is_none() && !action.secondary {
            cx.stop_propagation();
            self.send(window, cx);
        }
        // Shift+Enter continues to the editor's own insertion/undo handling.
    }

    fn navigate(&mut self, down: bool, cx: &mut Context<Self>) {
        if self.palette {
            cx.stop_propagation();
            let count = self.choices(cx).len();
            if count > 0 {
                self.highlight((self.selected + if down { 1 } else { count - 1 }) % count);
                cx.notify();
            }
        }
    }
}

#[cfg(windows)]
fn flash_inbox(window: &Window) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows_sys::Win32::UI::WindowsAndMessaging::{FlashWindowEx, FLASHWINFO, FLASHW_TRAY};
    let Ok(handle) = HasWindowHandle::window_handle(window) else {
        return;
    };
    if let RawWindowHandle::Win32(win) = handle.as_raw() {
        let info = FLASHWINFO {
            cbSize: std::mem::size_of::<FLASHWINFO>() as u32,
            hwnd: win.hwnd.get() as _,
            dwFlags: FLASHW_TRAY,
            uCount: 3,
            dwTimeout: 0,
        };
        // SAFETY: The borrowed GPUI window and stack-allocated request live through this synchronous call.
        unsafe {
            FlashWindowEx(&info);
        }
    }
}

impl Render for Desktop {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.board.unread != self.last_unread {
            let title = if self.board.unread == 0 {
                "Omnitrix".to_string()
            } else {
                format!("({}) Omnitrix", self.board.unread)
            };
            window.set_window_title(&title);
            #[cfg(windows)]
            if self.board.unread > self.last_unread && !window.is_window_active() {
                flash_inbox(window);
            }
            self.last_unread = self.board.unread;
        }
        let width = window.viewport_size().width;
        let rail = width >= px(900.);
        let root = div()
            .size_full()
            .flex()
            .relative()
            .bg(rgb(view::CANVAS))
            .text_color(rgb(view::TEXT))
            .text_size(px(14.))
            .font_family("Segoe UI")
            .on_action(
                cx.listener(|this, _: &NewChat, window, cx| this.execute(Command::New, window, cx)),
            )
            .on_action(
                cx.listener(|this, _: &Assistant, w, cx| this.execute(Command::Assistant, w, cx)),
            )
            .on_action(cx.listener(|this, _: &Commands, window, cx| {
                this.show_palette(!this.palette, window, cx)
            }))
            .on_action(cx.listener(|this, _: &Skills, window, cx| this.browse_skills(window, cx)))
            .on_action(cx.listener(|this, _: &OpenProject, window, cx| {
                this.execute(Command::OpenProject, window, cx)
            }))
            .on_action(cx.listener(|this, _: &Handover, window, cx| {
                this.execute(Command::Review(ReviewKind::Handover), window, cx)
            }))
            .capture_action(cx.listener(|this, _: &ApplyDraft, window, cx| {
                this.finish_review(true, window, cx);
            }))
            .capture_action(cx.listener(|this, _: &AllowOnce, _, cx| this.decide(true, cx)))
            .capture_action(cx.listener(|this, _: &DenyOnce, _, cx| this.decide(false, cx)))
            .capture_action(cx.listener(|this, _: &Stop, _, cx| this.stop(cx)))
            .capture_action(cx.listener(Self::enter))
            .capture_action(cx.listener(|this, _: &input::MoveUp, _, cx| this.navigate(false, cx)))
            .capture_action(cx.listener(|this, _: &input::MoveDown, _, cx| this.navigate(true, cx)))
            .capture_action(cx.listener(|this, _: &input::Escape, window, cx| {
                if this.pending().is_some() {
                    cx.stop_propagation();
                    this.decide(false, cx);
                } else if this.review.is_some() {
                    cx.stop_propagation();
                    this.finish_review(false, window, cx);
                } else if this.assistant {
                    cx.stop_propagation();
                    this.execute(Command::Assistant, window, cx);
                } else if this.palette {
                    cx.stop_propagation();
                    this.show_palette(false, window, cx);
                }
            }))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                let key = &event.keystroke;
                if key.modifiers.alt {
                    if let Ok(number @ 1..=9) = key.key.parse::<usize>() {
                        this.execute(Command::Switch(number - 1), window, cx);
                    }
                }
            }));
        if let Some(request) = self.pending() {
            if !self.approval_focus.is_focused(window) {
                self.approval_focus.focus(window);
            }
            return root.child(self.approval_panel(request, cx));
        }
        if self.approval_focus.is_focused(window) {
            self.chat().draft.focus_handle(cx).focus(window);
        }
        if let Some(review) = &self.review {
            return root.child(self.review_panel(review, cx));
        }
        if self.assistant {
            return root
                .when(rail, |el| el.child(self.rail(cx)))
                .child(self.organizer(width < px(620.), cx));
        }
        root.when(rail, |el| el.child(self.rail(cx)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(self.header(rail, width < px(600.), cx))
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .flex()
                            .flex_col()
                            .items_center()
                            .px_5()
                            .child(self.transcript(window, cx))
                            .child(self.composer(window, cx)),
                    ),
            )
            .when(self.palette, |el| el.child(self.command_palette(cx)))
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        gpui_component::init(cx);
        Theme::change(ThemeMode::Dark, None, cx);
        Theme::global_mut(cx).font_family = "Segoe UI".into();
        cx.bind_keys([
            KeyBinding::new("ctrl-y", AllowOnce, Some("Approval")),
            KeyBinding::new("escape", DenyOnce, Some("Approval")),
            KeyBinding::new("ctrl-.", Stop, None),
            KeyBinding::new("ctrl-n", NewChat, None),
            KeyBinding::new("ctrl-k", Commands, None),
            KeyBinding::new("ctrl-o", OpenProject, None),
            KeyBinding::new("ctrl-i", Assistant, None),
            KeyBinding::new("ctrl-j", Skills, None),
            KeyBinding::new("ctrl-h", Handover, None),
            KeyBinding::new("ctrl-enter", ApplyDraft, Some("Input")),
            KeyBinding::new(
                "shift-enter",
                input::Enter { secondary: true },
                Some("Input"),
            ),
        ]);
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let minimum = size(px(460.), px(440.));
        let mut initial = size(px(1120.), px(740.));
        if let Some(display) = cx.primary_display() {
            let screen = display.bounds().size;
            initial.width = (screen.width - px(48.)).clamp(minimum.width, initial.width);
            initial.height = (screen.height - px(96.)).clamp(minimum.height, initial.height);
        }
        let bounds = Bounds::centered(None, initial, cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(minimum),
                ..Default::default()
            },
            |window, cx| {
                window.set_window_title("Omnitrix");
                let desktop = cx.new(|cx| Desktop::new(window, cx));
                cx.new(|cx| Root::new(desktop, window, cx))
            },
        )
        .expect("Could not open Omnitrix");
        cx.activate(true);
    });
}
