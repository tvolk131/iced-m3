//! Baseline Material floating action buttons, composed from the shared button.
use crate::{Button, Element, Theme, TypeScale, tokens};
use iced::{Alignment, Length, widget};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FabSize {
    Small,
    #[default]
    Regular,
    Large,
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FabColor {
    #[default]
    Primary,
    Secondary,
    Tertiary,
    Surface,
}
/// A primary action with passive icon content and optional label. The app owns
/// placement; use ordinary iced layout/stack widgets to float it over content.
/// See the [rendered examples](crate::guide::components::fab) for appearance variants and interaction.
pub struct Fab<'a, Message> {
    typography: crate::Typography,
    target_size: crate::TargetSize,
    icon: Element<'a, Message>,
    label: Option<widget::text::Fragment<'a>>,
    size: FabSize,
    color: FabColor,
    action: Option<Message>,
    disabled: bool,
    extended: bool,
    lowered: bool,
}
/// An icon-only floating action button. Prefer [`icon`](fn@crate::icon) for SVG content:
///
/// ```rust
/// use iced::widget::svg::Handle;
/// use iced_m3::{Element, FabSize, fab, icon};
///
/// let add = Handle::from_memory(br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M11 4h2v7h7v2h-7v7h-2v-7H4v-2h7z"/></svg>"#);
/// let regular: Element<'_, ()> = fab(icon(add.clone())).on_press(()).into();
/// let large: Element<'_, ()> = fab(icon(add).size(36))
///     .size(FabSize::Large).on_press(()).into();
/// ```
///
/// Supply passive icon content sized to **24×24 logical pixels** for Small or
/// Regular (the default), or **36×36** for Large. Custom widgets are supported;
/// the FAB centers their layout box without scaling their artwork or correcting
/// its optical alignment. Text glyphs such as `text("+")` can look off-center
/// because font baselines and line heights do not center the visible ink.
/// SVG artwork should be centered within a square view box.
#[cfg_attr(iced_m3_doc_media, doc = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/generated/fab-primary.md")))]
pub fn fab<'a, Message: 'a>(icon: impl Into<Element<'a, Message>>) -> Fab<'a, Message> {
    Fab {
        typography: crate::Typography::default(),
        target_size: crate::TargetSize::Compact,
        icon: icon.into(),
        label: None,
        size: FabSize::Regular,
        color: FabColor::Primary,
        action: None,
        disabled: false,
        extended: true,
        lowered: false,
    }
}
/// A floating action button with a label. Prefer [`icon`](fn@crate::icon) for SVG content:
///
/// ```rust
/// use iced::widget::svg::Handle;
/// use iced_m3::{Element, extended_fab, icon};
///
/// let add = Handle::from_memory(br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M11 4h2v7h7v2h-7v7h-2v-7H4v-2h7z"/></svg>"#);
/// let action: Element<'_, ()> = extended_fab(icon(add), "New note")
///     .on_press(()).into();
/// ```
///
/// Supply passive icon content sized to **24×24 logical pixels**, including when
/// collapsed with [`Fab::extended(false)`](Fab::extended). The button is 56 logical
/// pixels tall and uses LabelLarge typography. Custom widgets are supported;
/// the FAB centers their layout box without scaling their artwork or correcting
/// its optical alignment. Text glyphs such as `text("+")` can look off-center
/// because font baselines and line heights do not center the visible ink.
/// SVG artwork should be centered within a square view box.
/// See the [FAB showcase](crate::guide::components::fab) for extended and icon-only variants.
pub fn extended_fab<'a, Message: 'a>(
    icon: impl Into<Element<'a, Message>>,
    label: impl widget::text::IntoFragment<'a>,
) -> Fab<'a, Message> {
    Fab {
        label: Some(label.into_fragment()),
        ..fab(icon)
    }
}
impl<'a, Message: 'a> Fab<'a, Message> {
    /// Reserve a minimum interaction area around the visible control.
    pub fn target_size(mut self, size: crate::TargetSize) -> Self {
        self.target_size = size;
        self
    }
    pub(crate) fn with_typography(mut self, typography: crate::Typography) -> Self {
        self.typography = typography;
        self
    }
    /// Animate showing or hiding an extended FAB's label. Keep the widget in
    /// the tree and change this flag to expand or collapse it. The icon remains
    /// 24 logical pixels and the button remains 56 logical pixels tall.
    /// This has no effect on an icon-only [`fab`].
    pub fn extended(mut self, extended: bool) -> Self {
        self.extended = extended;
        self
    }
    /// Set the icon-only button size. Supply a 24×24 logical-pixel icon for
    /// [`FabSize::Small`] or [`FabSize::Regular`], or 36×36 for [`FabSize::Large`]
    /// (for example, `fab(icon(handle).size(36)).size(FabSize::Large)`).
    /// This changes the button dimensions, not the supplied artwork's size.
    /// Extended FABs always use Regular dimensions and a 24×24 icon, even when
    /// their label is collapsed; this setting has no effect on them.
    pub fn size(mut self, size: FabSize) -> Self {
        self.size = size;
        self
    }
    /// Use elevation 1 at rest and 2 on hover for a less prominent FAB.
    pub fn lowered(mut self, lowered: bool) -> Self {
        self.lowered = lowered;
        self
    }
    pub fn color(mut self, color: FabColor) -> Self {
        self.color = color;
        self
    }
    pub fn on_press(mut self, message: Message) -> Self {
        self.action = Some(message);
        self
    }
    pub fn on_press_maybe(mut self, message: Option<Message>) -> Self {
        self.action = message;
        self
    }
    /// Omitting the action also disables the button. Disabled FABs are a library
    /// convenience; apps should normally hide unavailable primary actions.
    /// This override retains the action and is independent of builder order.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}
impl<'a, Message: Clone + 'a> From<Fab<'a, Message>> for Element<'a, Message> {
    fn from(value: Fab<'a, Message>) -> Self {
        let size = if value.label.is_some() {
            FabSize::Regular
        } else {
            value.size
        };
        let (dimension, radius, icon_size) = match size {
            FabSize::Small => (tokens::size::FAB_SMALL, crate::ShapeScale::Medium, 24.0),
            FabSize::Regular => (tokens::size::FAB, crate::ShapeScale::Large, 24.0),
            FabSize::Large => (tokens::size::FAB_LARGE, crate::ShapeScale::ExtraLarge, 36.0),
        };
        let icon = widget::container(value.icon)
            .center_x(icon_size)
            .center_y(icon_size);
        let extended = value.label.is_some();
        let content: Element<'a, Message> = if let Some(label) = value.label {
            let label = value.typography.text(label, TypeScale::LabelLarge);
            widget::row![
                icon,
                crate::reveal::reveal(
                    widget::row![widget::space().width(12), label, widget::space().width(4)],
                    value.extended,
                    true
                )
            ]
            .spacing(0)
            .align_y(Alignment::Center)
            .into()
        } else {
            icon.into()
        };
        Button::new(content)
            .target_size(value.target_size)
            .width(if extended {
                Length::Shrink
            } else {
                Length::Fixed(dimension)
            })
            .height(dimension)
            .padding(if extended {
                iced::Padding {
                    top: 0.0,
                    bottom: 0.0,
                    left: 16.0,
                    right: 16.0,
                }
            } else {
                iced::Padding::ZERO
            })
            .shape_role(radius)
            .elevated_style()
            .elevation_levels(
                if value.lowered { 1 } else { 3 },
                if value.lowered { 2 } else { 4 },
            )
            .palette(move |theme: &Theme| {
                let c = theme.colors;
                match value.color {
                    FabColor::Primary => (c.primary_container, c.on_primary_container),
                    FabColor::Secondary => (c.secondary_container, c.on_secondary_container),
                    FabColor::Tertiary => (c.tertiary_container, c.on_tertiary_container),
                    FabColor::Surface => (
                        if value.lowered {
                            c.surface_container_low
                        } else {
                            c.surface_container_high
                        },
                        c.primary,
                    ),
                }
            })
            .on_press_maybe(value.action)
            .disabled(value.disabled)
            .into()
    }
}
