//! Expressive action compositions, sharing the existing Material interaction layer.
use crate::{Button, Element, MenuItem, Theme, TypeScale};
use iced::{Border, Length, widget};
mod group;
/// Actions with coordinated press feedback and optional neighbor compression.
/// Children keep their widget/focus state while their layout changes.
/// See the [visual examples and variants](crate::guide::components::button_group).
pub struct ButtonGroup<'a, Message> {
    buttons: Vec<Button<'a, Message>>,
    connected: bool,
    expanded_ratio: Option<f32>,
    width: Length,
}
/// Standard groups request 15% press expansion. The resting target is
/// bounded by neighboring padding; springs retain overshoot and release rebound
/// while spare padding protects the original space available to child content.
/// See the [component showcase](crate::guide::components::button_group) for variants and motion.
#[cfg_attr(iced_m3_doc_media, doc = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/generated/button_group-primary.md")))]
pub fn button_group<'a, Message>(
    buttons: impl IntoIterator<Item = Button<'a, Message>>,
) -> ButtonGroup<'a, Message> {
    ButtonGroup {
        buttons: buttons.into_iter().collect(),
        connected: false,
        expanded_ratio: None,
        width: Length::Fill,
    }
}
impl<Message> ButtonGroup<'_, Message> {
    /// Use equal widths by default. Choose `Length::Shrink` to fit each button
    /// to its content or explicit width. Narrow parents constrain the group.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }
    /// Use 2px gaps and connected corners. Presses change shape in place
    /// unless an explicit expansion ratio is supplied.
    /// Standard groups use 18px gaps for XS, 12px for S, and 8px for M–XL.
    /// Mixed groups use the largest requested gap throughout.
    pub fn connected(mut self, connected: bool) -> Self {
        self.connected = connected;
        self
    }
    /// Requested width growth as a fraction of the resting button width.
    /// Zero disables deformation. Values are clamped to 0..=1; non-finite values
    /// are ignored. The target is limited by immediate neighbors' padding.
    /// Spring overshoot may use their remaining padding, but never content space.
    pub fn expanded_ratio(mut self, ratio: f32) -> Self {
        if ratio.is_finite() {
            self.expanded_ratio = Some(ratio.clamp(0.0, 1.0));
        }
        self
    }
}
impl<'a, Message: Clone + 'a> From<ButtonGroup<'a, Message>> for Element<'a, Message> {
    fn from(group: ButtonGroup<'a, Message>) -> Self {
        let last = group.buttons.len().saturating_sub(1);
        let spacing = if group.connected {
            2.0
        } else {
            group
                .buttons
                .iter()
                .map(Button::group_spacing)
                .fold(0.0, f32::max)
        };
        let buttons = group
            .buttons
            .into_iter()
            .enumerate()
            .map(|(i, button)| {
                let button = button.grouped();
                if group.connected {
                    button
                        .corner_roles([
                            if i == 0 {
                                crate::ShapeScale::Full
                            } else {
                                crate::ShapeScale::Small
                            },
                            if i == last {
                                crate::ShapeScale::Full
                            } else {
                                crate::ShapeScale::Small
                            },
                            if i == last {
                                crate::ShapeScale::Full
                            } else {
                                crate::ShapeScale::Small
                            },
                            if i == 0 {
                                crate::ShapeScale::Full
                            } else {
                                crate::ShapeScale::Small
                            },
                        ])
                        .pressed_roles([
                            if i == 0 {
                                crate::ShapeScale::Full
                            } else {
                                crate::ShapeScale::ExtraSmall
                            },
                            if i == last {
                                crate::ShapeScale::Full
                            } else {
                                crate::ShapeScale::ExtraSmall
                            },
                            if i == last {
                                crate::ShapeScale::Full
                            } else {
                                crate::ShapeScale::ExtraSmall
                            },
                            if i == 0 {
                                crate::ShapeScale::Full
                            } else {
                                crate::ShapeScale::ExtraSmall
                            },
                        ])
                } else {
                    button
                }
            })
            .collect();
        crate::focus::group(Element::new(group::Group {
            buttons,
            width: group.width,
            spacing,
            ratio: group
                .expanded_ratio
                .unwrap_or(if group.connected { 0.0 } else { 0.15 }),
        }))
    }
}
#[cfg_attr(iced_m3_doc_media, doc = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/generated/split_button-primary.md")))]
pub fn split_button<'a, Message: Clone + 'a>(
    label: impl widget::text::IntoFragment<'a>,
    action: Message,
    items: impl IntoIterator<Item = MenuItem<'a, Message>>,
) -> Element<'a, Message> {
    split_button_with_typography(label, action, items, crate::Typography::default())
}
pub(crate) fn split_button_with_typography<'a, Message: Clone + 'a>(
    label: impl widget::text::IntoFragment<'a>,
    action: Message,
    items: impl IntoIterator<Item = MenuItem<'a, Message>>,
    typography: crate::Typography,
) -> Element<'a, Message> {
    widget::row![
        crate::button(label)
            .with_typography(typography.clone())
            .on_press(action)
            .expressive(true)
            .corner_roles([
                crate::ShapeScale::LargeIncreased,
                crate::ShapeScale::ExtraSmall,
                crate::ShapeScale::ExtraSmall,
                crate::ShapeScale::LargeIncreased
            ]),
        crate::menu::split_menu(items, typography)
    ]
    .spacing(2)
    .into()
}
/// See the [rendered examples](crate::guide::components::toolbar).
pub struct Toolbar<'a, Message> {
    items: Vec<Element<'a, Message>>,
    floating: bool,
    vertical: bool,
}
/// A row or column of controls sharing one Tab stop. Unhandled arrows/Home/End
/// move focus; focused editors and sliders retain their editing keys. Tab exits
/// the group. Defaults to a horizontal, non-floating toolbar.
#[cfg_attr(iced_m3_doc_media, doc = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/generated/toolbar-primary.md")))]
pub fn toolbar<'a, Message>(
    items: impl IntoIterator<Item = Element<'a, Message>>,
) -> Toolbar<'a, Message> {
    Toolbar {
        items: items.into_iter().collect(),
        floating: false,
        vertical: false,
    }
}
impl<Message> Toolbar<'_, Message> {
    pub fn floating(mut self, floating: bool) -> Self {
        self.floating = floating;
        self
    }
    pub fn vertical(mut self, vertical: bool) -> Self {
        self.vertical = vertical;
        self
    }
}
impl<'a, Message: 'a> From<Toolbar<'a, Message>> for Element<'a, Message> {
    fn from(toolbar: Toolbar<'a, Message>) -> Self {
        let items: Element<'a, Message> = if toolbar.vertical {
            widget::Column::with_children(toolbar.items)
                .spacing(8)
                .into()
        } else {
            widget::Row::with_children(toolbar.items)
                .spacing(8)
                .align_y(iced::Alignment::Center)
                .into()
        };
        crate::focus::group(crate::elevation::themed(
            widget::container(items)
                .padding(12)
                .width(if toolbar.floating || toolbar.vertical {
                    Length::Shrink
                } else {
                    Length::Fill
                })
                .style(move |theme: &Theme| widget::container::Style {
                    background: Some(theme.colors.surface_container.into()),
                    border: Border {
                        radius: theme.shapes.corners(if toolbar.floating {
                            crate::ShapeScale::ExtraLargeIncreased
                        } else {
                            crate::ShapeScale::None
                        }),
                        ..Default::default()
                    },

                    ..Default::default()
                }),
            if toolbar.floating { 3.0 } else { 0.0 },
            if toolbar.floating {
                crate::ShapeScale::ExtraLargeIncreased
            } else {
                crate::ShapeScale::None
            },
        ))
    }
}
/// See the [rendered examples](crate::guide::components::fab_menu).
pub struct FabMenuItem<'a, Message> {
    label: String,
    icon: Element<'a, Message>,
    action: Message,
}
impl<'a, Message> FabMenuItem<'a, Message> {
    pub fn new(
        label: impl Into<String>,
        icon: impl Into<Element<'a, Message>>,
        action: Message,
    ) -> Self {
        Self {
            label: label.into(),
            icon: icon.into(),
            action,
        }
    }
}
/// Keep the menu in the tree while closed for exit animation. App messages close
/// it after choosing an action. Position this composition at the bottom end.
#[cfg_attr(iced_m3_doc_media, doc = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/generated/fab_menu-primary.md")))]
pub fn fab_menu<'a, Message: Clone + 'a>(
    icon: impl Into<Element<'a, Message>>,
    open: bool,
    toggle: Message,
    items: impl IntoIterator<Item = FabMenuItem<'a, Message>>,
) -> Element<'a, Message> {
    fab_menu_with_typography(icon, open, toggle, items, crate::Typography::default())
}
pub(crate) fn fab_menu_with_typography<'a, Message: Clone + 'a>(
    icon: impl Into<Element<'a, Message>>,
    open: bool,
    toggle: Message,
    items: impl IntoIterator<Item = FabMenuItem<'a, Message>>,
    typography: crate::Typography,
) -> Element<'a, Message> {
    let items = widget::Column::with_children(items.into_iter().map(|item| {
        Button::new(
            widget::row![
                typography.text(item.label, TypeScale::LabelLarge),
                widget::container(item.icon).center_x(24).center_y(24)
            ]
            .spacing(16)
            .align_y(iced::Alignment::Center),
        )
        .variant(crate::ButtonVariant::Tonal)
        .height(56)
        .on_press(item.action)
        .expressive(true)
        .into()
    }))
    .spacing(8)
    .align_x(iced::Alignment::End);
    crate::focus::group(
        widget::column![
            crate::reveal::reveal(
                widget::column![items, widget::space().height(8)],
                open,
                false
            ),
            crate::fab(if open {
                Element::new(crate::glyph::Glyph::Close)
            } else {
                icon.into()
            })
            .on_press(toggle)
        ]
        .align_x(iced::Alignment::End),
    )
}
