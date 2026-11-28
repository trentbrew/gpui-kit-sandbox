//! A small GPUI Kit lab bench.
//!
//! Everything here is deliberately disposable: it exists to answer questions
//! about GPUI Kit's rendering, input, focus, theming, and ergonomics on this
//! machine before any of it is considered for real TurtleOS surfaces.

use gpui_kit::component::{
    ActiveTheme, Theme, ThemeMode,
    button::{Button, ButtonVariants},
    checkbox::Checkbox,
    input::{Input, InputEvent, InputState},
    label::Label,
    switch::Switch,
    *,
};
use gpui_kit::*;

struct Sandbox {
    clicks: usize,
    input: Entity<InputState>,
    echo: SharedString,
    agreed: bool,
    notifications: bool,
    rows: Vec<String>,
    // Subscriptions die with the view; keep them alive here.
    _subscriptions: Vec<Subscription>,
}

impl Sandbox {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("Type here — try an IME, emoji, or paste")
        });

        let subscription =
            cx.subscribe_in(&input, window, |this, state, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change) {
                    this.echo = state.read(cx).value();
                    cx.notify();
                }
            });

        Self {
            clicks: 0,
            input,
            echo: SharedString::default(),
            agreed: false,
            notifications: true,
            rows: Vec::new(),
            _subscriptions: vec![subscription],
        }
    }
}

impl Render for Sandbox {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (background, foreground, muted, muted_foreground) = {
            let theme = cx.theme();
            (
                theme.background,
                theme.foreground,
                theme.muted,
                theme.muted_foreground,
            )
        };

        let dark = cx.theme().mode.is_dark();
        let next_mode = if dark {
            ThemeMode::Light
        } else {
            ThemeMode::Dark
        };

        let rows = self
            .rows
            .iter()
            .enumerate()
            .map(|(index, row)| {
                div()
                    .id(("row", index))
                    .w_full()
                    .p_2()
                    .rounded_md()
                    .bg(muted)
                    .child(row.clone())
            })
            .collect::<Vec<_>>();

        v_flex()
            .size_full()
            .p_6()
            .gap_4()
            .bg(background)
            .text_color(foreground)
            .child(
                h_flex()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .child(
                        v_flex()
                            .gap_1()
                            .child(Label::new("GPUI Kit sandbox"))
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(muted_foreground)
                                    .child("Rendering, input, focus, and theme probes"),
                            ),
                    )
                    .child(
                        Button::new("theme")
                            .label(if dark { "Use light" } else { "Use dark" })
                            .on_click(cx.listener(move |this, _, window, cx| {
                                Theme::change(next_mode, Some(window), cx);
                                this.clicks += 1;
                                cx.notify();
                            })),
                    ),
            )
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(
                        Button::new("add-row")
                            .primary()
                            .label("Add row")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.clicks += 1;
                                this.rows.push(format!("Row {}", this.rows.len() + 1));
                                cx.notify();
                            })),
                    )
                    .child(div().text_sm().text_color(muted_foreground).child(format!(
                        "{} clicks · {} rows",
                        self.clicks,
                        self.rows.len()
                    ))),
            )
            .child(Input::new(&self.input).w_full())
            .child(div().text_sm().child(if self.echo.is_empty() {
                "Input echo appears here".into()
            } else {
                format!("Echo: {}", self.echo)
            }))
            .child(
                h_flex()
                    .gap_6()
                    .items_center()
                    .child(
                        Checkbox::new("agree")
                            .label("Checkbox")
                            .checked(self.agreed)
                            .on_change(cx.listener(|this, checked, _, cx| {
                                this.agreed = *checked;
                                cx.notify();
                            })),
                    )
                    .child(
                        Switch::new("notifications")
                            .label("Switch")
                            .checked(self.notifications)
                            .on_change(cx.listener(|this, checked, _, cx| {
                                this.notifications = *checked;
                                cx.notify();
                            })),
                    ),
            )
            .child(
                v_flex().w_full().gap_2().children(rows).child(
                    div()
                        .text_sm()
                        .text_color(muted_foreground)
                        .child("Rows are appended in the view's render tree"),
                ),
            )
    }
}

fn main() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(move |cx| {
            gpui_kit::init(cx);

            let window_options = WindowOptions {
                window_bounds: Some(WindowBounds::centered(None, size(px(900.), px(640.)), cx)),
                // Without these the Wayland surface has an empty app_id and
                // title, so compositor rules and window switchers see a blank.
                app_id: Some("gpui-kit-sandbox".into()),
                titlebar: Some(TitlebarOptions {
                    title: Some("GPUI Kit sandbox".into()),
                    ..Default::default()
                }),
                ..Default::default()
            };

            gpui_kit::open_window(window_options, cx, |window, cx| {
                cx.new(|cx| Sandbox::new(window, cx))
            })
            .expect("Failed to open window");
        });
}
