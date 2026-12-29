//! Composable variants built on the shared focus, state, and popup primitives.
use crate::{Button, ButtonVariant, Element, SurfaceVariant, Theme, TypeScale};
use iced::advanced::{Widget, layout, widget::Tree};
use iced::{Border, Length, widget};
/// See the [rendered examples](crate::guide::components::card).
pub struct Card<'a, Message> {
    content: Element<'a, Message>,
    variant: SurfaceVariant,
    action: Option<Message>,
    width: Length,
    disabled: bool,
    dragged: bool,
}
#[cfg_attr(iced_m3_doc_media, doc = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/generated/card-primary.md")))]
pub fn card<'a, Message>(content: impl Into<Element<'a, Message>>) -> Card<'a, Message> {
    Card {
        content: content.into(),
        variant: SurfaceVariant::Filled,
        action: None,
        width: Length::Fill,
        disabled: false,
        dragged: false,
    }
}
impl<'a, Message> Card<'a, Message> {
    pub fn variant(mut self, variant: SurfaceVariant) -> Self {
        self.variant = variant;
        self
    }
    pub fn on_press(mut self, message: Message) -> Self {
        self.action = Some(message);
        self
    }
    /// Disable the card action and all interactive children.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// Application-controlled drag appearance. Suppresses activation while dragging;
    /// the application owns drag recognition, positioning, and drop behavior.
    pub fn dragged(mut self, dragged: bool) -> Self {
        self.dragged = dragged;
        self
    }
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }
}
impl<'a, Message: Clone + 'a> From<Card<'a, Message>> for Element<'a, Message> {
    fn from(card: Card<'a, Message>) -> Self {
        Button::new(widget::container(card.content).width(Length::Fill))
            .variant(match card.variant {
                SurfaceVariant::Outlined => ButtonVariant::Outlined,
                SurfaceVariant::Elevated => ButtonVariant::Elevated,
                SurfaceVariant::Filled => ButtonVariant::Text,
            })
            .palette(move |theme| {
                (
                    match card.variant {
                        SurfaceVariant::Outlined => theme.colors.surface,
                        SurfaceVariant::Filled => theme.colors.surface_container_highest,
                        SurfaceVariant::Elevated => theme.colors.surface_container_low,
                    },
                    theme.colors.on_surface,
                )
            })
            .outline_color(|theme, focused| {
                if focused {
                    theme.colors.on_surface
                } else {
                    theme.colors.outline_variant
                }
            })
            .elevation_levels(
                u8::from(card.variant == SurfaceVariant::Elevated),
                if card.variant == SurfaceVariant::Elevated {
                    2
                } else {
                    1
                },
            )
            .shape_role(crate::ShapeScale::Medium)
            .padding(16)
            .width(card.width)
            .interactive_children(card.disabled || card.dragged)
            .on_press_maybe(if card.disabled || card.dragged {
                None
            } else {
                card.action
            })
            .card_state(card.variant, card.disabled, card.dragged)
            .into()
    }
}
/// A 6px status dot; an anchored badge preserves its target's size.
/// See the [component showcase](crate::guide::components::badge) for rendered family examples.
pub fn badge_dot<'a, Message: 'a>() -> widget::Container<'a, Message, Theme> {
    widget::container(widget::space())
        .width(6)
        .height(6)
        .style(|theme: &Theme| widget::container::Style {
            background: Some(theme.colors.error.into()),
            border: Border {
                radius: 3.0.into(),
                ..Default::default()
            },
            ..Default::default()
        })
}
/// Anchor a [count](crate::badge) or a [dot](badge_dot) (`None`) at the upper
/// right of the supplied icon. The icon keeps its layout and hit area. Leave
/// room above and to the right for the badge to extend past the icon.
/// See the [component showcase](crate::guide::components::badge) for rendered family examples.
pub fn badged<'a, Message: 'a>(
    content: impl Into<Element<'a, Message>>,
    count: Option<u32>,
) -> Element<'a, Message> {
    badged_with_typography(content, count, &crate::Typography::default())
}
pub(crate) fn badged_with_typography<'a, Message: 'a>(
    content: impl Into<Element<'a, Message>>,
    count: Option<u32>,
    typography: &crate::Typography,
) -> Element<'a, Message> {
    let badge = match count {
        Some(count) => crate::components::badge_with_typography(count, typography),
        None => badge_dot(),
    };
    anchor_badge(content, badge, count.is_none())
}

/// Attach a [short status](crate::badge_text) of up to four characters to an
/// icon. Like [`badged`], the badge can extend past the icon's upper-right corner.
pub fn badged_text<'a, Message: 'a>(
    content: impl Into<Element<'a, Message>>,
    label: impl AsRef<str>,
) -> Element<'a, Message> {
    anchor_badge(content, crate::badge_text(label), false)
}

pub(crate) fn anchor_badge<'a, Message: 'a>(
    content: impl Into<Element<'a, Message>>,
    badge: widget::Container<'a, Message, Theme>,
    dot: bool,
) -> Element<'a, Message> {
    let layer = BadgeLayer {
        badge: badge.into(),
        dot,
    };
    widget::stack![content.into(), Element::new(layer)].into()
}

struct BadgeLayer<'a, Message> {
    badge: Element<'a, Message>,
    dot: bool,
}

impl<Message> Widget<Message, Theme, iced::Renderer> for BadgeLayer<'_, Message> {
    crate::widget_delegate::delegate!(Message, badge, [children, diff, size, operate, draw]);

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        // Stack supplies the icon size. Measure the passive badge independently
        // so even a large label can grow upward and to the right. Overlap by
        // the same amounts as AndroidX Material 3 BadgedBox.
        let badge = self.badge.as_widget_mut().layout(
            &mut tree.children[0],
            renderer,
            &layout::Limits::NONE,
        );
        let (horizontal, vertical) = if self.dot { (6., 6.) } else { (12., 14.) };
        let y = vertical - badge.size().height;
        badge.move_to((limits.max().width - horizontal, y))
    }
}
/// See the [component showcase](crate::guide::components::divider) for rendered family examples.
pub fn vertical_divider<'a>() -> widget::Rule<'a, Theme> {
    widget::rule::vertical(1)
}
/// Rich hints open on click or keyboard activation, so their actions stay reachable.
/// Tab traverses actions then dismisses the hint and continues to the next page
/// control. Shift+Tab from the first action dismisses to the trigger. Escape also
/// returns to the trigger; action activation dismisses and publishes its message.
/// Use [`crate::focus::scope`] around the page for traversal outside the hint.
#[cfg_attr(iced_m3_doc_media, doc = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/generated/rich_tooltip-primary.md")))]
pub fn rich_tooltip<'a, Message: Clone + 'a>(
    trigger: impl Into<Element<'a, Message>>,
    title: impl Into<String>,
    body: impl Into<Element<'a, Message>>,
) -> crate::Menu<'a, Message> {
    rich_tooltip_with_typography(trigger, title, body, &crate::Typography::default())
}
pub(crate) fn rich_tooltip_with_typography<'a, Message: Clone + 'a>(
    trigger: impl Into<Element<'a, Message>>,
    title: impl Into<String>,
    body: impl Into<Element<'a, Message>>,
    typography: &crate::Typography,
) -> crate::Menu<'a, Message> {
    crate::menu::rich_popup(
        trigger,
        crate::elevation::themed(
            widget::container(crate::staged::part(
                widget::column![
                    typography.text(title.into(), TypeScale::TitleSmall),
                    body.into()
                ]
                .spacing(12),
                crate::staged::Part::Popup(false),
            ))
            .padding(16)
            .width(Length::Fill)
            .style(|theme: &Theme| widget::container::Style {
                background: Some(theme.colors.surface_container.into()),
                text_color: Some(theme.colors.on_surface_variant),
                border: Border {
                    radius: theme.shapes.corners(crate::ShapeScale::Medium),
                    ..Default::default()
                },

                ..Default::default()
            }),
            2.0,
            crate::ShapeScale::Medium,
        ),
    )
}
