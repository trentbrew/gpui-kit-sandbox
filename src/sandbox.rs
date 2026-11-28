use std::time::Duration;

use gpui_kit::component::{
    ActiveTheme, Disableable as _, IconName, Sizable as _, Theme, ThemeMode,
    accordion::Accordion,
    alert::Alert,
    avatar::Avatar,
    badge::Badge,
    button::{Button, ButtonVariants},
    checkbox::Checkbox,
    description_list::DescriptionList,
    input::{Input, InputEvent, InputState, Textarea, TextareaState},
    label::Label,
    progress::Progress,
    radio::{Radio, RadioGroup},
    scroll::ScrollableElement as _,
    separator::Separator,
    skeleton::Skeleton,
    spinner::Spinner,
    switch::Switch,
    tab::{Tab, TabBar},
    tag::Tag,
    *,
};
use gpui_kit::*;
use smol::Timer;

use crate::omarchy;

#[derive(Clone, Copy)]
struct Colors {
    muted: Hsla,
    muted_fg: Hsla,
    border: Hsla,
}

pub struct Sandbox {
    tab: usize,
    clicks: usize,
    rows: Vec<String>,
    input: Entity<InputState>,
    echo: SharedString,
    textarea: Entity<TextareaState>,
    checked: bool,
    switch_on: bool,
    radio: Option<usize>,
    omarchy_name: String,
    omarchy_mode: ThemeMode,
    _subscriptions: Vec<Subscription>,
}

impl Sandbox {
    pub fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
        omarchy_theme: Option<omarchy::OmarchyTheme>,
    ) -> Self {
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

        let textarea = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder("Multi-line notes, auto-growing")
                .auto_grow(2, 6)
        });

        let (omarchy_name, omarchy_mode) = match omarchy_theme {
            Some(theme) => (theme.name, theme.mode),
            None => ("GPUI default".to_string(), Theme::global(cx).mode),
        };

        // Follow live Omarchy theme switches. `theme.generation` changes on
        // every `omarchy theme set`, so a cheap poll is enough.
        let mut seen = omarchy::generation();
        cx.spawn(async move |this, cx| {
            loop {
                Timer::after(Duration::from_secs(2)).await;
                let next = omarchy::generation();
                if next == seen {
                    continue;
                }
                seen = next;
                if this.update(cx, |this, cx| this.sync_omarchy(cx)).is_err() {
                    break;
                }
            }
        })
        .detach();

        Self {
            tab: std::env::var("SHOWCASE_TAB")
                .ok()
                .and_then(|value| value.parse().ok())
                .unwrap_or(0),
            clicks: 0,
            rows: Vec::new(),
            input,
            echo: SharedString::default(),
            textarea,
            checked: false,
            switch_on: true,
            radio: Some(0),
            omarchy_name,
            omarchy_mode,
            _subscriptions: vec![subscription],
        }
    }

    fn sync_omarchy(&mut self, cx: &mut Context<Self>) {
        if let Some(theme) = omarchy::apply(cx) {
            self.omarchy_name = theme.name;
            self.omarchy_mode = theme.mode;
            cx.notify();
        }
    }

    fn controls(&mut self, cx: &mut Context<Self>, colors: &Colors) -> impl IntoElement {
        let muted = colors.muted;

        v_flex()
            .gap_6()
            .child(section(
                "Buttons",
                "Variants, sizes, and disabled state",
                v_flex()
                    .gap_3()
                    .child(
                        h_flex()
                            .gap_2()
                            .flex_wrap()
                            .child(Button::new("btn-primary").primary().label("Primary"))
                            .child(Button::new("btn-secondary").secondary().label("Secondary"))
                            .child(Button::new("btn-danger").danger().label("Danger"))
                            .child(Button::new("btn-success").success().label("Success"))
                            .child(Button::new("btn-warning").warning().label("Warning"))
                            .child(Button::new("btn-ghost").ghost().label("Ghost"))
                            .child(Button::new("btn-link").link().label("Link"))
                            .child(Button::new("btn-outline").outline().label("Outline"))
                            .child(Button::new("btn-disabled").label("Disabled").disabled(true)),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(Button::new("btn-icon").primary().icon(IconName::Check))
                            .child(Button::new("btn-small").small().label("Small"))
                            .child(Button::new("btn-large").large().label("Large")),
                    ),
                colors,
            ))
            .child(section(
                "Selection",
                "Controlled checkbox, switch, and radio group",
                v_flex()
                    .gap_3()
                    .child(
                        h_flex()
                            .gap_6()
                            .items_center()
                            .child(
                                Checkbox::new("checkbox")
                                    .label("Checkbox")
                                    .checked(self.checked)
                                    .on_change(cx.listener(|this, checked, _, cx| {
                                        this.checked = *checked;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Switch::new("switch")
                                    .label("Switch")
                                    .checked(self.switch_on)
                                    .on_change(cx.listener(|this, checked, _, cx| {
                                        this.switch_on = *checked;
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(
                        RadioGroup::horizontal("radio")
                            .selected_index(self.radio)
                            .children([
                                Radio::new("radio-a").label("Alpha"),
                                Radio::new("radio-b").label("Beta"),
                                Radio::new("radio-c").label("Gamma"),
                            ])
                            .on_change(cx.listener(|this, index, _, cx| {
                                this.radio = Some(*index);
                                cx.notify();
                            })),
                    ),
                colors,
            ))
            .child(section(
                "Tags and badges",
                "Status colour and overlay count",
                h_flex()
                    .gap_2()
                    .flex_wrap()
                    .items_center()
                    .child(Tag::primary().child("primary"))
                    .child(Tag::secondary().child("secondary"))
                    .child(Tag::success().child("success"))
                    .child(Tag::warning().child("warning"))
                    .child(Tag::danger().child("danger"))
                    .child(Tag::info().child("info"))
                    .child(Tag::new().outline().child("outline"))
                    .child(
                        Badge::new()
                            .count(4)
                            .child(Avatar::new().name("Ada Lovelace")),
                    ),
                colors,
            ))
            .child(section(
                "Dynamic state",
                "Rows appended in the view's render tree",
                v_flex()
                    .gap_2()
                    .child(
                        h_flex()
                            .gap_3()
                            .items_center()
                            .child(Button::new("add-row").primary().label("Add row").on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.clicks += 1;
                                    this.rows.push(format!("Row {}", this.rows.len() + 1));
                                    cx.notify();
                                }),
                            ))
                            .child(div().text_sm().text_color(colors.muted_fg).child(format!(
                                "{} clicks · {} rows",
                                self.clicks,
                                self.rows.len()
                            ))),
                    )
                    .child(v_flex().gap_1().children(self.rows.iter().enumerate().map(
                        |(index, row)| {
                            div()
                                .id(("row", index))
                                .w_full()
                                .p_2()
                                .rounded_md()
                                .bg(muted)
                                .child(row.clone())
                        },
                    ))),
                colors,
            ))
    }

    fn inputs(&mut self, _cx: &mut Context<Self>, colors: &Colors) -> impl IntoElement {
        v_flex()
            .gap_6()
            .child(section(
                "Text input",
                "Typing, paste, IME, and a live subscription",
                v_flex()
                    .gap_3()
                    .child(Input::new(&self.input).w_full())
                    .child(
                        div()
                            .text_sm()
                            .text_color(colors.muted_fg)
                            .child(if self.echo.is_empty() {
                                "Echo appears here".into()
                            } else {
                                format!("Echo: {}", self.echo)
                            }),
                    ),
                colors,
            ))
            .child(section(
                "Textarea",
                "Multi-line with auto-grow",
                Textarea::new(&self.textarea).w_full().h(px(96.)),
                colors,
            ))
            .child(section(
                "Disabled input",
                "Read-only presentation of the same state",
                Input::new(&self.input).w_full().disabled(true),
                colors,
            ))
            .child(section(
                "Theme note",
                "The input, caret, selection, and ring all come from colors.toml",
                div()
                    .text_sm()
                    .text_color(colors.muted_fg)
                    .child("Switch themes with `omarchy theme set <name>`; this window follows within two seconds, or press the reload button."),
                colors,
            ))
    }

    fn feedback(&mut self, _cx: &mut Context<Self>, colors: &Colors) -> impl IntoElement {
        v_flex()
            .gap_6()
            .child(section(
                "Alerts",
                "Info, success, warning, and error",
                v_flex()
                    .gap_2()
                    .child(Alert::info("alert-info", "Info alert").title("Info"))
                    .child(Alert::success("alert-success", "Success alert").title("Success"))
                    .child(Alert::warning("alert-warning", "Warning alert").title("Warning"))
                    .child(Alert::error("alert-error", "Error alert").title("Error")),
                colors,
            ))
            .child(section(
                "Progress",
                "Determinate and indeterminate",
                v_flex()
                    .gap_3()
                    .child(Progress::new("progress-25").value(25.).w_full())
                    .child(Progress::new("progress-60").value(60.).w_full())
                    .child(Progress::new("progress-loading").loading(true).w_full()),
                colors,
            ))
            .child(section(
                "Loading",
                "Spinner and skeleton placeholders",
                h_flex().gap_6().items_center().child(Spinner::new()).child(
                    v_flex()
                        .gap_2()
                        .w(px(220.))
                        .child(Skeleton::new().w_full().h(px(12.)))
                        .child(Skeleton::new().w(px(160.)).h(px(12.)))
                        .child(Skeleton::new().w(px(190.)).h(px(12.))),
                ),
                colors,
            ))
            .child(section(
                "Identity",
                "Avatar with a badge overlay",
                h_flex()
                    .gap_4()
                    .items_center()
                    .child(Avatar::new().name("Trent Brew"))
                    .child(Avatar::new().name("Ada Lovelace"))
                    .child(Badge::new().dot().child(Avatar::new().name("Grace Hopper"))),
                colors,
            ))
    }

    fn data(&mut self, _cx: &mut Context<Self>, colors: &Colors) -> impl IntoElement {
        v_flex()
            .gap_6()
            .child(section(
                "Active theme",
                "Read directly from Omarchy's state directory",
                DescriptionList::new()
                    .columns(2)
                    .item("Theme", SharedString::from(self.omarchy_name.clone()), 1)
                    .item("Mode", omarchy::mode_label(self.omarchy_mode), 1)
                    .item("Source", "~/.local/state/omarchy/current/theme", 1)
                    .item("Reload", "automatic, 2s poll", 1),
                colors,
            ))
            .child(section(
                "Accordion",
                "Expandable sections",
                Accordion::new("accordion")
                    .item(|item| {
                        item.title("What is this?")
                            .child(div().text_sm().child("A disposable GPUI Kit lab bench for TurtleOS experiments."))
                    })
                    .item(|item| {
                        item.title("Does it follow Omarchy?")
                            .open(true)
                            .child(div().text_sm().child("Yes. The palette is re-read from the active theme and applied through Theme::update."))
                    })
                    .item(|item| {
                        item.title("Is it a shell replacement?")
                            .child(div().text_sm().child("No. This is a normal client window, not a layer-shell surface."))
                    }),
                colors,
            ))
            .child(section(
                "Separators",
                "Horizontal and labelled",
                v_flex()
                    .gap_3()
                    .child(Separator::horizontal().label("Section"))
                    .child(Separator::horizontal())
                    .child(
                        div()
                            .text_sm()
                            .text_color(colors.muted_fg)
                            .child("Border and separator colours derive from the foreground token."),
                    ),
                colors,
            ))
    }
}

fn section(
    title: &str,
    hint: &str,
    content: impl IntoElement,
    colors: &Colors,
) -> impl IntoElement {
    v_flex()
        .w_full()
        .gap_2()
        .child(Label::new(title))
        .child(
            div()
                .text_sm()
                .text_color(colors.muted_fg)
                .child(hint.to_string()),
        )
        .child(content)
        .child(div().h(px(1.)).w_full().bg(colors.border))
}

impl Render for Sandbox {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (background, foreground, muted_fg, border) = {
            let theme = cx.theme();
            (
                theme.background,
                theme.foreground,
                theme.muted_foreground,
                theme.border,
            )
        };
        let colors = Colors {
            muted: cx.theme().muted,
            muted_fg,
            border,
        };

        let content = match self.tab {
            0 => self.controls(cx, &colors).into_any_element(),
            1 => self.inputs(cx, &colors).into_any_element(),
            2 => self.feedback(cx, &colors).into_any_element(),
            _ => self.data(cx, &colors).into_any_element(),
        };

        v_flex()
            .size_full()
            .p_6()
            .gap_4()
            .bg(background)
            .text_color(foreground)
            .child(
                h_flex()
                    .w_full()
                    .items_start()
                    .justify_between()
                    .child(
                        v_flex()
                            .gap_1()
                            .child(Label::new("GPUI Kit × Omarchy"))
                            .child(div().text_sm().text_color(muted_fg).child(format!(
                                "{} · {} · component showcase",
                                self.omarchy_name,
                                omarchy::mode_label(self.omarchy_mode)
                            ))),
                    )
                    .child(
                        Button::new("reload-theme")
                            .label("Reload Omarchy theme")
                            .on_click(cx.listener(|this, _, _, cx| this.sync_omarchy(cx))),
                    ),
            )
            .child(
                TabBar::new("showcase-tabs")
                    .selected_index(self.tab)
                    .children([
                        Tab::new().label("Controls"),
                        Tab::new().label("Inputs"),
                        Tab::new().label("Feedback"),
                        Tab::new().label("Data"),
                    ])
                    .on_click(cx.listener(|this, index, _, cx| {
                        this.tab = *index;
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .w_full()
                    .flex_1()
                    .child(content)
                    .overflow_y_scrollbar(),
            )
    }
}
