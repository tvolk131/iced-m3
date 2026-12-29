//! Small components composed from shared tokens, iced widgets, and Button.
use crate::{
    Button, ButtonVariant, Element, Theme,
    theme::alpha,
    tokens::{self, TypeScale},
};
use iced::{Border, Color, Length, widget};

/// Material text styles. Text remains an ordinary iced text widget.
#[cfg_attr(iced_m3_doc_media, doc = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/generated/typography-primary.md")))]
pub fn typography<'a>(
    content: impl widget::text::IntoFragment<'a>,
    scale: TypeScale,
) -> widget::Text<'a, Theme> {
    crate::Typography::default().text(content, scale)
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SurfaceVariant {
    #[default]
    Filled,
    Outlined,
    Elevated,
}
/// A card/surface accepting arbitrary iced content.
/// See the [rendered examples](crate::guide::components::surface).
pub struct Surface<'a, Message> {
    content: Element<'a, Message>,
    variant: SurfaceVariant,
    padding: iced::Padding,
    width: Length,
}
#[cfg_attr(iced_m3_doc_media, doc = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/generated/surface-primary.md")))]
pub fn surface<'a, Message: 'a>(content: impl Into<Element<'a, Message>>) -> Surface<'a, Message> {
    Surface {
        content: content.into(),
        variant: SurfaceVariant::Filled,
        padding: tokens::spacing::LG.into(),
        width: Length::Fill,
    }
}
impl<Message> Surface<'_, Message> {
    pub fn variant(mut self, variant: SurfaceVariant) -> Self {
        self.variant = variant;
        self
    }
    pub fn padding(mut self, padding: impl Into<iced::Padding>) -> Self {
        self.padding = padding.into();
        self
    }
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }
}
impl<'a, Message: 'a> From<Surface<'a, Message>> for Element<'a, Message> {
    fn from(value: Surface<'a, Message>) -> Self {
        crate::elevation::themed(
            widget::container(value.content)
                .padding(value.padding)
                .width(value.width)
                .style(move |t: &Theme| {
                    let c = t.colors;
                    widget::container::Style {
                        background: Some(
                            match value.variant {
                                SurfaceVariant::Outlined => c.surface,
                                SurfaceVariant::Filled => c.surface_container_highest,
                                SurfaceVariant::Elevated => c.surface_container_low,
                            }
                            .into(),
                        ),
                        text_color: Some(c.on_surface),
                        border: Border {
                            radius: t.shapes.corners(crate::ShapeScale::Medium),
                            width: if value.variant == SurfaceVariant::Outlined {
                                1.0
                            } else {
                                0.0
                            },
                            color: c.outline_variant,
                        },

                        ..Default::default()
                    }
                }),
            if value.variant == SurfaceVariant::Elevated {
                1.0
            } else {
                0.0
            },
            crate::ShapeScale::Medium,
        )
    }
}

/// A horizontal semantic divider.
#[cfg_attr(iced_m3_doc_media, doc = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/generated/divider-primary.md")))]
pub fn divider<'a>() -> widget::Rule<'a, Theme> {
    widget::rule::horizontal(tokens::size::OUTLINE)
}

/// A circular 40px action by default, with centered 24px artwork.
/// Use [`Button::size`] and [`Button::icon_width`] for the current Material sizes
/// and narrow/default/wide widths. Supply artwork at
/// [`crate::ButtonSize::icon_button_icon_size`]; arbitrary widgets are not resized.
/// Prefer [`crate::icon()`] with an SVG: text layout bounds include font metrics
/// and need not center the visible glyph.
#[cfg_attr(iced_m3_doc_media, doc = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/generated/icon_button-primary.md")))]
pub fn icon_button<'a, Message: 'a>(icon: impl Into<Element<'a, Message>>) -> Button<'a, Message> {
    Button::new(
        widget::container(icon)
            .center_x(Length::Fill)
            .center_y(Length::Fill),
    )
    .icon_style()
    .variant(ButtonVariant::Text)
}

/// A selectable filter/assist chip. App state owns the selection.
/// See the [component showcase](crate::guide::components::filter_chip) for rendered family examples.
pub fn chip<'a, Message: 'a>(
    label: impl widget::text::IntoFragment<'a>,
    selected: bool,
) -> Button<'a, Message> {
    chip_with_typography(
        label,
        selected,
        &crate::Typography::default(),
        crate::Recipe::Baseline,
    )
}
pub(crate) fn chip_with_typography<'a, Message: 'a>(
    label: impl widget::text::IntoFragment<'a>,
    selected: bool,
    typography: &crate::Typography,
    recipe: crate::Recipe,
) -> Button<'a, Message> {
    Button::new(typography.text(label, TypeScale::Label))
        .variant(ButtonVariant::Outlined)
        .chip_style(selected, false, recipe)
        .padding([6.0, 16.0])
        .height((typography.style(TypeScale::Label).line_height + 12.0).max(tokens::size::CHIP))
        .shape_role(if recipe == crate::Recipe::Expressive {
            crate::ShapeScale::Medium
        } else {
            crate::ShapeScale::Small
        })
}

/// A standalone count badge. Counts above 99 display `99+`, and zero displays `0`.
/// Use [`crate::badged`] to attach it to an icon or [`badge_text`] for a short status.
#[cfg_attr(iced_m3_doc_media, doc = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/generated/badge-primary.md")))]
pub fn badge<'a, Message: 'a>(count: u32) -> widget::Container<'a, Message, Theme> {
    badge_with_typography(count, &crate::Typography::default())
}
pub(crate) fn badge_with_typography<'a, Message: 'a>(
    count: u32,
    typography: &crate::Typography,
) -> widget::Container<'a, Message, Theme> {
    let label = if count > 99 {
        "99+".into()
    } else {
        count.to_string()
    };
    badge_label(label, typography)
}

/// A standalone status such as `NEW` or `LIVE`. Keeps the first four Unicode
/// grapheme clusters after trimming and displays line breaks as spaces.
/// Use [`crate::badged_text`] to attach the status to an icon.
pub fn badge_text<'a, Message: 'a>(
    label: impl AsRef<str>,
) -> widget::Container<'a, Message, Theme> {
    badge_text_with_typography(label.as_ref(), &crate::Typography::default())
}

pub(crate) fn badge_text_with_typography<'a, Message: 'a>(
    label: &str,
    typography: &crate::Typography,
) -> widget::Container<'a, Message, Theme> {
    use unicode_segmentation::UnicodeSegmentation;
    let label = label
        .trim()
        .graphemes(true)
        .take(4)
        .map(|g| {
            if g.chars().any(char::is_whitespace) {
                " "
            } else {
                g
            }
        })
        .collect();
    badge_label(label, typography)
}

fn badge_label<'a, Message: 'a>(
    label: String,
    typography: &crate::Typography,
) -> widget::Container<'a, Message, Theme> {
    let style = typography.style(TypeScale::LabelSmall);
    let height = style.line_height.max(16.);
    let padding = 4.;
    // A zero-height spacer sets a minimum diameter without constraining wide glyphs.
    let content = widget::column![
        widget::space().width(height - 2. * padding),
        style.text(label).wrapping(widget::text::Wrapping::None),
    ]
    .align_x(iced::Alignment::Center);
    widget::container(content)
        .padding([0.0, padding])
        .center_x(Length::Shrink)
        .center_y(height)
        .style(|theme: &Theme| widget::container::Style {
            background: Some(theme.colors.error.into()),
            text_color: Some(theme.colors.on_error),
            border: Border {
                radius: tokens::shape::FULL.into(),
                ..Default::default()
            },
            ..Default::default()
        })
}

/// Compatibility re-export; the animated checkbox now has its own builder.
pub use crate::checkbox::checkbox;

/// A Material switch: 52×32 track, changing thumb size, and internal animation.
/// With a theme motion scheme, thumb position and size use Fast spatial springs
/// (including overshoot), while colors use Fast effects. Pressing snaps to the
/// enlarged thumb; releasing or cancelling springs back to its resting size.
/// Without a scheme, the baseline duration-based motion is retained. Reduced
/// motion makes transitions immediate.
/// See the [visual examples and variants](crate::guide::components::switch).
pub struct Switch<'a, Message> {
    typography: crate::Typography,
    icons: bool,
    checked: bool,
    label: Option<String>,
    on_toggle: Option<Box<dyn Fn(bool) -> Message + 'a>>,
    disabled: bool,
    width: Length,
}
/// See the [component showcase](crate::guide::components::switch) for variants and motion.
#[cfg_attr(iced_m3_doc_media, doc = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/generated/switch-primary.md")))]
pub fn switch<'a, Message>(checked: bool) -> Switch<'a, Message> {
    Switch {
        typography: crate::Typography::default(),
        icons: false,
        checked,
        label: None,
        on_toggle: None,
        disabled: false,
        width: Length::Shrink,
    }
}
impl<'a, Message> Switch<'a, Message> {
    pub(crate) fn with_typography(mut self, typography: crate::Typography) -> Self {
        self.typography = typography;
        self
    }
    pub fn icons(mut self, enabled: bool) -> Self {
        self.icons = enabled;
        self
    }
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }
    pub fn on_toggle(mut self, callback: impl Fn(bool) -> Message + 'a) -> Self {
        self.on_toggle = Some(Box::new(callback));
        self
    }
    /// Disable interaction without discarding the handler (default: false).
    /// Builder order does not affect this override. Clearing it still requires
    /// a handler before the control can respond.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }
}
impl<'a, Message: 'a> From<Switch<'a, Message>> for Element<'a, Message> {
    fn from(value: Switch<'a, Message>) -> Self {
        let mut control = crate::checkbox(value.checked)
            .with_typography(value.typography)
            .into_switch()
            .switch_icons(value.icons)
            .disabled(value.disabled)
            .width(value.width);
        if let Some(label) = value.label {
            control = control.label(label);
        }
        if let Some(handler) = value.on_toggle {
            control = control.on_toggle(handler);
        }
        control.into()
    }
}

impl widget::checkbox::Catalog for Theme {
    type Class<'a> = widget::checkbox::StyleFn<'a, Self>;
    fn default<'a>() -> Self::Class<'a> {
        Box::new(|theme, status| {
            use widget::checkbox::Status;
            let (checked, hovered, enabled) = match status {
                Status::Active { is_checked } => (is_checked, false, true),
                Status::Hovered { is_checked } => (is_checked, true, true),
                Status::Disabled { is_checked } => (is_checked, false, false),
            };
            let c = theme.colors;
            let outline = if enabled {
                if checked {
                    c.primary
                } else {
                    c.on_surface_variant
                }
            } else {
                alpha(c.on_surface, 0.38)
            };
            widget::checkbox::Style {
                background: if checked {
                    outline
                } else if hovered {
                    alpha(c.primary, tokens::state::HOVER)
                } else {
                    Color::TRANSPARENT
                }
                .into(),
                icon_color: if enabled { c.on_primary } else { c.surface },
                border: Border {
                    radius: 2.0.into(),
                    width: 2.0,
                    color: outline,
                },
                text_color: Some(if enabled {
                    c.on_surface
                } else {
                    alpha(c.on_surface, 0.38)
                }),
            }
        })
    }
    fn style(
        &self,
        class: &Self::Class<'_>,
        status: widget::checkbox::Status,
    ) -> widget::checkbox::Style {
        class(self, status)
    }
}
impl widget::rule::Catalog for Theme {
    type Class<'a> = widget::rule::StyleFn<'a, Self>;
    fn default<'a>() -> Self::Class<'a> {
        Box::new(|theme| widget::rule::Style {
            color: theme.colors.outline_variant,
            radius: 0.0.into(),
            fill_mode: widget::rule::FillMode::Full,
            snap: true,
        })
    }
    fn style(&self, class: &Self::Class<'_>) -> widget::rule::Style {
        class(self)
    }
}
