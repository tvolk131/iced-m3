//! Expressive time pickers share the same draft and callback boundary as the
//! original dial. The two wheels advance independently, without carrying.
use super::*;
use crate::{ShapeScale, TargetSize, Typography, glyph::Glyph};
use iced::Alignment;
use std::rc::Rc;

pub(super) fn view<'a, Message: Clone + 'a>(
    mut picker: TimePicker<'a, Message>,
) -> Element<'a, Message> {
    let widgets = picker.typography.widgets().target_size(TargetSize::Touch);
    let dial = !picker.scroll && !picker.input_mode;
    let horizontal = dial && picker.horizontal;
    let framed = dial || picker.on_cancel.is_some() || picker.on_confirm.is_some();
    let value = picker.value;
    let hour = if picker.format24 {
        value.hour()
    } else {
        value.hour12()
    };
    let valid = picker.input_time();
    let submit = if picker.input_mode {
        valid.ok().and_then(|time| {
            picker
                .on_confirm
                .as_ref()
                .or(picker.on_change.as_ref())
                .map(|f| f(time))
        })
    } else {
        picker.on_confirm.as_ref().map(|f| f(value))
    };
    let mut toggle = picker.on_toggle_input.take().map(|message| {
        let (icon, hint) = match (picker.input_mode, picker.scroll) {
            (false, _) => (Glyph::Keyboard, "Type time"),
            (true, true) => (Glyph::Scroll, "Switch to scroll fields"),
            (true, false) => (Glyph::Clock, "Switch to clock"),
        };
        Element::from(widgets.tooltip(
            widgets.icon_button(Element::new(icon)).on_press(message),
            hint,
        ))
    });
    let has_toggle = toggle.is_some();
    let mut periods = periods(&picker, horizontal, framed);
    let (hours, minutes) = if picker.input_mode {
        inputs(&mut picker, hour, submit.clone())
    } else if picker.scroll {
        wheels(&mut picker, hour)
    } else {
        displays(&picker, hour)
    };
    let colon = widgets
        .typography(":", TypeScale::DisplayLarge)
        .width(16)
        .align_x(Alignment::Center)
        .wrapping(widget::text::Wrapping::None);
    let slots = widget::row![hours, colon, minutes]
        .align_y(Alignment::Center)
        .width(Length::Fill);
    let mut side = widget::Column::new().spacing(0).align_x(Alignment::Center);
    if !horizontal && let Some(period) = periods.take() {
        side = side.push(period);
    }
    if !framed && let Some(action) = toggle.take() {
        side = side.push(action);
    }
    let mut controls = widget::row![slots].spacing(8).align_y(Alignment::Center);
    if !horizontal && (!picker.format24 || (!framed && has_toggle)) {
        controls = controls.push(side);
    }
    let mut body = widget::Column::new().spacing(12);
    if let Some(title) = picker.title.take() {
        body = body.push(widgets.typography(title, TypeScale::LabelMedium));
    }
    if dial {
        let face = clock(&mut picker);
        if horizontal {
            let mut left = widget::column![controls].width(216).spacing(16);
            if let Some(period) = periods {
                left = left.push(period);
            }
            body = body.push(
                widget::row![left, face]
                    .align_y(Alignment::Center)
                    .spacing(32),
            );
        } else {
            body = body
                .push(controls)
                .push(widget::container(face).center_x(Length::Fill));
        }
    } else {
        body = body.push(controls);
        if picker.input_mode && valid.is_err() {
            body = body.push(error_text(&picker.typography, picker.format24));
        }
    }
    if toggle.is_some()
        || picker.on_cancel.is_some()
        || picker.on_confirm.is_some()
        || picker.input_mode
    {
        let mut actions = widget::Row::new().spacing(8).align_y(Alignment::Center);
        if let Some(toggle) = toggle {
            actions = actions.push(toggle);
        }
        actions = actions.push(widget::space().width(Length::Fill));
        if let Some(cancel) = picker.on_cancel {
            actions = actions.push(
                widgets
                    .button("Cancel")
                    .variant(ButtonVariant::Text)
                    .on_press(cancel),
            );
        }
        if picker.input_mode || picker.on_confirm.is_some() {
            actions = actions.push(
                widgets
                    .button(if picker.on_confirm.is_some() {
                        "OK"
                    } else {
                        "Apply"
                    })
                    .variant(ButtonVariant::Text)
                    .on_press_maybe(submit),
            );
        }
        body = body.push(actions);
    }
    let width = if horizontal {
        560.
    } else if framed {
        if picker.format24 && !dial { 240. } else { 304. }
    } else if picker.format24 && !has_toggle {
        216.
    } else {
        272.
    };
    widget::container(body)
        .width(width)
        .padding(if horizontal {
            24
        } else if framed {
            12
        } else {
            0
        })
        .style(move |theme: &Theme| widget::container::Style {
            background: framed.then_some(theme.colors.surface_container_high.into()),
            text_color: Some(theme.colors.on_surface),
            border: Border {
                radius: theme.shapes.corners(ShapeScale::ExtraLarge),
                ..Default::default()
            },
            ..Default::default()
        })
        .into()
}

fn inputs<'a, Message: Clone + 'a>(
    picker: &mut TimePicker<'a, Message>,
    hour: u8,
    submit: Option<Message>,
) -> (Element<'a, Message>, Element<'a, Message>) {
    let value = picker.value;
    let entry = |draft: Option<(String, Box<dyn Fn(String) -> Message + 'a>)>,
                 fallback: u8,
                 part: TimePart| {
        let (text, handler) =
            draft.map_or_else(|| (format!("{fallback:02}"), None), |(s, f)| (s, Some(f)));
        let invalid = !valid_part(&text, part, picker.format24);
        let style = picker.typography.emphasized(TypeScale::DisplayLarge);
        widget::text_input("", &text)
            .font(style.font)
            .size(style.size)
            .line_height(iced::advanced::text::LineHeight::Absolute(
                style.line_height.into(),
            ))
            .align_x(iced::alignment::Horizontal::Center)
            .padding([((120. - style.line_height) / 2.).max(8.), 4.])
            .width(Length::Fill)
            .on_input_maybe(handler)
            .on_submit_maybe(submit.clone())
            .style(move |theme: &Theme, status| {
                let c = theme.colors;
                let focused = matches!(status, widget::text_input::Status::Focused { .. });
                let color = if invalid { c.error } else { c.primary };
                widget::text_input::Style {
                    background: c.surface_container_lowest.into(),
                    border: Border {
                        radius: theme.shapes.corners(ShapeScale::Large),
                        width: if focused || invalid { 2. } else { 0. },
                        color,
                    },
                    value: if status == widget::text_input::Status::Disabled {
                        crate::theme::alpha(c.on_surface, 0.38)
                    } else if focused || invalid {
                        color
                    } else {
                        c.on_surface
                    },
                    placeholder: c.on_surface_variant,
                    icon: c.on_surface_variant,
                    selection: c.secondary_container,
                }
            })
            .into()
    };
    (
        entry(picker.hour_input.take(), hour, TimePart::Hour),
        entry(picker.minute_input.take(), value.minute(), TimePart::Minute),
    )
}

fn wheels<'a, Message: Clone + 'a>(
    picker: &mut TimePicker<'a, Message>,
    hour: u8,
) -> (Element<'a, Message>, Element<'a, Message>) {
    let widgets = picker.typography.widgets();
    let value = picker.value;
    let format24 = picker.format24;
    let change: Option<Rc<dyn Fn(Time) -> Message + 'a>> = picker.on_change.take().map(Rc::from);
    let hour_options = if format24 { 0..=23 } else { 1..=12 };
    let mut hours = widgets
        .scroll_field(hour_options, hour)
        .format(|v| format!("{v:02}"))
        .width(Length::Fill)
        .looping(true);
    let mut minutes = widgets
        .scroll_field(0..=59, value.minute())
        .format(|v| format!("{v:02}"))
        .width(Length::Fill)
        .looping(true);
    if let Some(change) = change {
        let h = change.clone();
        hours = hours.on_change(move |hour| {
            let next = Time { hour, ..value };
            h(if format24 {
                next
            } else {
                next.with_period(value.is_pm())
            })
        });
        minutes = minutes.on_change(move |minute| change(Time { minute, ..value }));
    }
    (hours.into(), minutes.into())
}

fn displays<'a, Message: Clone + 'a>(
    picker: &TimePicker<'a, Message>,
    hour: u8,
) -> (Element<'a, Message>, Element<'a, Message>) {
    let value = picker.value;
    let display = |n: u8, part| {
        let selected = picker.part == part;
        let style = picker.typography.emphasized(TypeScale::DisplayLarge);
        crate::Button::new(
            style
                .text(format!("{n:02}"))
                .wrapping(widget::text::Wrapping::None),
        )
        .width(Length::Fill)
        .height(120.)
        .padding(0)
        .shape_role(ShapeScale::Large)
        .variant(if selected {
            ButtonVariant::Outlined
        } else {
            ButtonVariant::Text
        })
        .outline_color(|theme, _| theme.colors.primary)
        .palette(move |theme| {
            (
                theme.colors.surface_container_lowest,
                if selected {
                    theme.colors.primary
                } else {
                    theme.colors.on_surface
                },
            )
        })
        .on_press_maybe(picker.on_part.as_ref().map(|f| f(part)))
        .into()
    };
    (
        display(hour, TimePart::Hour),
        display(value.minute(), TimePart::Minute),
    )
}

fn periods<'a, Message: Clone + 'a>(
    picker: &TimePicker<'a, Message>,
    horizontal: bool,
    framed: bool,
) -> Option<Element<'a, Message>> {
    let value = picker.value;
    if picker.format24 {
        None
    } else {
        let (pm, am_message, pm_message) = if picker.input_mode {
            (
                picker
                    .input_period
                    .as_ref()
                    .map_or(value.is_pm(), |(pm, _)| *pm),
                picker.input_period.as_ref().map(|(_, f)| f(false)),
                picker.input_period.as_ref().map(|(_, f)| f(true)),
            )
        } else {
            (
                value.is_pm(),
                picker
                    .on_change
                    .as_ref()
                    .map(|f| f(value.with_period(false))),
                picker
                    .on_change
                    .as_ref()
                    .map(|f| f(value.with_period(true))),
            )
        };
        Some(period_selector(
            &picker.typography,
            pm,
            am_message,
            pm_message,
            horizontal,
            framed,
        ))
    }
}

fn period_selector<'a, Message: Clone + 'a>(
    typography: &Typography,
    pm: bool,
    am: Option<Message>,
    pm_message: Option<Message>,
    horizontal: bool,
    framed: bool,
) -> Element<'a, Message> {
    let period = |is_pm: bool, message| {
        let selected = pm == is_pm;
        crate::Button::new(typography.text(if is_pm { "PM" } else { "AM" }, TypeScale::LabelLarge))
            .width(if horizontal {
                100
            } else if framed {
                56
            } else {
                48
            })
            .height(if !horizontal && framed { 56 } else { 48 })
            .padding(0)
            .variant(ButtonVariant::Text)
            .shape_role(ShapeScale::Full)
            .expressive(true)
            .selected(selected)
            .palette(move |t| {
                if selected {
                    (t.colors.primary_container, t.colors.on_primary_container)
                } else {
                    (
                        t.colors.surface_container_lowest,
                        t.colors.on_surface_variant,
                    )
                }
            })
            .on_press_maybe(message)
    };
    let (am_button, pm_button) = (period(false, am), period(true, pm_message));
    let choices: Element<'a, Message> = if horizontal {
        widget::row![am_button, pm_button].spacing(16).into()
    } else {
        widget::column![am_button, pm_button]
            .spacing(if framed { 8 } else { 0 })
            .into()
    };
    focus::group_with_active(choices, usize::from(pm))
}
