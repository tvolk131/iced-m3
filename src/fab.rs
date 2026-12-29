//! Material floating action buttons, composed from the shared button.
use crate::{Button, Element, Theme, TypeScale, tokens};
use iced::{Alignment, Length, widget};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FabSize {
    /// Legacy compact 40px icon-only FAB.
    Small,
    /// 56px, also called Small in the Expressive extended FAB family.
    #[default]
    Regular,
    /// 96px with 36px artwork.
    Large,
    // Append new sizes to preserve the existing discriminants.
    /// 80px with 28px artwork.
    Medium,
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FabColor {
    #[default]
    Primary,
    Secondary,
    Tertiary,
    Surface,
}
impl FabSize {
    /// Visible height and collapsed width in logical pixels.
    pub const fn dimension(self) -> f32 {
        match self {
            Self::Small => tokens::size::FAB_SMALL,
            Self::Regular => tokens::size::FAB,
            Self::Medium => 80.,
            Self::Large => tokens::size::FAB_LARGE,
        }
    }
    /// Artwork size for the passive icon slot.
    pub const fn icon_size(self) -> f32 {
        match self {
            Self::Small | Self::Regular => 24.,
            Self::Medium => 28.,
            Self::Large => 36.,
        }
    }
    pub(crate) fn shape(self) -> crate::ShapeScale {
        match self {
            Self::Small => crate::ShapeScale::Medium,
            Self::Regular => crate::ShapeScale::Large,
            Self::Medium => crate::ShapeScale::LargeIncreased,
            Self::Large => crate::ShapeScale::ExtraLarge,
        }
    }
}

impl FabColor {
    pub(crate) fn palette(
        self,
        theme: &Theme,
        accent: bool,
        lowered: bool,
    ) -> (iced::Color, iced::Color) {
        let c = theme.colors;
        match self {
            Self::Primary if accent => (c.primary, c.on_primary),
            Self::Secondary if accent => (c.secondary, c.on_secondary),
            Self::Tertiary if accent => (c.tertiary, c.on_tertiary),
            Self::Primary => (c.primary_container, c.on_primary_container),
            Self::Secondary => (c.secondary_container, c.on_secondary_container),
            Self::Tertiary => (c.tertiary_container, c.on_tertiary_container),
            Self::Surface => (
                if lowered {
                    c.surface_container_low
                } else {
                    c.surface_container_high
                },
                c.primary,
            ),
        }
    }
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
    recipe: crate::Recipe,
    accent: bool,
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
/// Regular (the default), **28×28** for Medium or **36×36** for Large.
/// The FAB centers the layout box without scaling the artwork or correcting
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
        recipe: crate::Recipe::Baseline,
        accent: false,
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
/// Baseline extended FABs are 56px tall with a 24px icon and LabelLarge text.
/// For Expressive sizes, use [`FabSize::icon_size`] to size the icon, including
/// when collapsed with [`Fab::extended(false)`](Fab::extended).
/// The FAB centers the layout box without scaling the artwork or correcting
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
    /// Choose coordinated Expressive sizing and spacing for extended actions.
    pub fn recipe(mut self, recipe: crate::Recipe) -> Self {
        self.recipe = recipe;
        self
    }
    /// Use the accent and on-accent roles for the chosen color family.
    /// The default uses container roles. Surface ignores this option.
    pub fn accent(mut self, accent: bool) -> Self {
        self.accent = accent;
        self
    }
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
    /// the tree and change this flag to expand or collapse it at the same height.
    /// This has no effect on an icon-only [`fab`].
    pub fn extended(mut self, extended: bool) -> Self {
        self.extended = extended;
        self
    }
    /// Set the button size. Custom artwork keeps its size. With the Expressive
    /// recipe extended buttons use Regular, Medium and Large. Legacy Small
    /// maps to Regular for a labeled action. Baseline extended buttons keep
    /// the original 56px layout for all legacy size choices. Medium always
    /// uses the new 80px layout.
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
        let expressive = value.recipe == crate::Recipe::Expressive || value.size == FabSize::Medium;
        let size = if value.label.is_some() && (!expressive || value.size == FabSize::Small) {
            FabSize::Regular
        } else {
            value.size
        };
        let dimension = size.dimension();
        let icon_size = size.icon_size();
        let (role, inset, gap, extra) = match size {
            FabSize::Medium => (TypeScale::TitleLarge, 26., 12., 0.),
            FabSize::Large => (TypeScale::HeadlineSmall, 28., 16., 0.),
            _ if expressive => (TypeScale::LabelLarge, 16., 8., 0.),
            _ => (TypeScale::LabelLarge, 16., 12., 4.),
        };
        let icon = widget::container(value.icon)
            .center_x(icon_size)
            .center_y(icon_size);
        let extended = value.label.is_some();
        let content: Element<'a, Message> = if let Some(label) = value.label {
            let label = value.typography.text(label, role);
            let label = if expressive {
                label.wrapping(widget::text::Wrapping::None)
            } else {
                label
            };
            widget::row![
                icon,
                crate::reveal::reveal(
                    widget::row![
                        widget::space().width(gap),
                        label,
                        widget::space().width(extra)
                    ],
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
        let button = Button::new(content)
            .target_size(value.target_size)
            .width(if extended {
                Length::Shrink
            } else {
                Length::Fixed(dimension)
            });
        let button = if extended && expressive {
            button.minimum_width(dimension).minimum_height(dimension)
        } else {
            button.height(dimension)
        };
        button
            .padding(if extended {
                iced::Padding {
                    top: 0.0,
                    bottom: 0.0,
                    left: inset,
                    right: inset,
                }
            } else {
                iced::Padding::ZERO
            })
            .shape_role(size.shape())
            .elevated_style()
            .elevation_levels(
                if value.lowered { 1 } else { 3 },
                if value.lowered { 2 } else { 4 },
            )
            .palette(move |theme| value.color.palette(theme, value.accent, value.lowered))
            .on_press_maybe(value.action)
            .disabled(value.disabled)
            .into()
    }
}
