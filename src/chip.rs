//! Material chips. Selection, menus and removal are application-owned.
mod selection;
use crate::{Button, ButtonVariant, Element, TypeScale, glyph::Glyph};
use iced::{Alignment, Length, widget};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChipVariant {
    Assist,
    Suggestion,
    Filter,
    Input,
}

/// A compact action with an optional independent remove target.
/// Omit callbacks to disable actions. Icons should be passive, 18px content.
/// See the [rendered examples](crate::guide::components::filter_chip).
pub struct Chip<'a, Message> {
    typography: crate::Typography,
    target_size: crate::TargetSize,
    recipe: crate::Recipe,
    label: String,
    variant: ChipVariant,
    selected: bool,
    leading: Option<Element<'a, Message>>,
    on_press: Option<Message>,
    on_remove: Option<Message>,
    on_dropdown: Option<Message>,
    disabled: bool,
    width: Length,
    elevated: bool,
    avatar: bool,
    dropdown: bool,
}
/// See the [component showcase](crate::guide::components::filter_chip) for rendered family examples.
pub fn assist_chip<'a, Message>(label: impl Into<String>) -> Chip<'a, Message> {
    Chip::new(label, ChipVariant::Assist, false)
}
/// See the [component showcase](crate::guide::components::filter_chip) for rendered family examples.
pub fn suggestion_chip<'a, Message>(label: impl Into<String>) -> Chip<'a, Message> {
    Chip::new(label, ChipVariant::Suggestion, false)
}
#[cfg_attr(iced_m3_doc_media, doc = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/generated/filter_chip-primary.md")))]
pub fn filter_chip<'a, Message>(label: impl Into<String>, selected: bool) -> Chip<'a, Message> {
    Chip::new(label, ChipVariant::Filter, selected)
}
/// See the [component showcase](crate::guide::components::filter_chip) for rendered family examples.
pub fn input_chip<'a, Message>(label: impl Into<String>) -> Chip<'a, Message> {
    Chip::new(label, ChipVariant::Input, false)
}
impl<'a, Message> Chip<'a, Message> {
    /// Expressive filter and input chips round fully when selected.
    /// Assist and suggestion chips retain their baseline appearance.
    pub fn recipe(mut self, recipe: crate::Recipe) -> Self {
        self.recipe = recipe;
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
    fn new(label: impl Into<String>, variant: ChipVariant, selected: bool) -> Self {
        Self {
            typography: crate::Typography::default(),
            target_size: crate::TargetSize::Compact,
            recipe: crate::Recipe::Baseline,
            label: label.into(),
            variant,
            selected,
            leading: None,
            on_press: None,
            on_remove: None,
            on_dropdown: None,
            disabled: false,
            width: Length::Shrink,
            elevated: false,
            avatar: false,
            dropdown: false,
        }
    }
    pub fn elevated(mut self, elevated: bool) -> Self {
        self.elevated = elevated;
        self
    }
    pub fn avatar(mut self, avatar: impl Into<Element<'a, Message>>) -> Self {
        self.leading = Some(avatar.into());
        self.avatar = true;
        self
    }
    pub fn dropdown(mut self, dropdown: bool) -> Self {
        self.dropdown = dropdown;
        self
    }
    /// Give a filter chip an independent, focusable menu action. Combine
    /// with `TargetSize::Touch` to allocate two 48px interaction targets.
    pub fn on_dropdown(mut self, message: Message) -> Self {
        self.on_dropdown = Some(message);
        self
    }
    pub fn leading(mut self, icon: impl Into<Element<'a, Message>>) -> Self {
        self.leading = Some(icon.into());
        self.avatar = false;
        self
    }
    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(message);
        self
    }
    /// Input chips expose removal separately from selection/activation.
    /// In the Expressive recipe Delete or Backspace also removes a focused chip.
    pub fn on_remove(mut self, message: Message) -> Self {
        self.on_remove = Some(message);
        self
    }
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }
}
impl<'a, Message: Clone + 'a> From<Chip<'a, Message>> for Element<'a, Message> {
    fn from(chip: Chip<'a, Message>) -> Self {
        let selectable = matches!(chip.variant, ChipVariant::Filter | ChipVariant::Input);
        let selected = selectable && chip.selected;
        let variant = chip.variant;
        let recipe = if selectable {
            chip.recipe
        } else {
            crate::Recipe::Baseline
        };
        let expressive = recipe == crate::Recipe::Expressive;
        let delete = if expressive && variant == ChipVariant::Input {
            chip.on_remove.clone()
        } else {
            None
        };
        let action = match variant {
            ChipVariant::Filter => chip.on_dropdown,
            ChipVariant::Input => chip.on_remove,
            _ => None,
        };
        let enabled = !chip.disabled && (chip.on_press.is_some() || action.is_some());
        let gap = if expressive { 4. } else { 8. };
        // Baseline filters reserve their check slot. The Expressive text-only
        // configuration uses symmetric padding until a check is shown.
        let has_leading =
            chip.leading.is_some() || (variant == ChipVariant::Filter && (!expressive || selected));
        let mut content = widget::Row::new().spacing(gap).align_y(Alignment::Center);
        if has_leading {
            let leading = chip
                .leading
                .unwrap_or_else(|| widget::space().width(18).height(18).into());
            // Input chips retain their avatar/icon when selected. Filter chips
            // exchange their leading icon and check within a stable 18px slot.
            let mark = if variant == ChipVariant::Filter {
                selection::icon(leading, selected, enabled)
            } else {
                leading
            };
            content = content.push(
                widget::container(mark)
                    .center_x(if chip.avatar { 24 } else { 18 })
                    .center_y(if chip.avatar { 24 } else { 18 })
                    .style(move |theme: &crate::Theme| widget::container::Style {
                        text_color: Some(if !enabled {
                            crate::theme::alpha(theme.colors.on_surface, 0.38)
                        } else if selected && (expressive || variant == ChipVariant::Filter) {
                            theme.colors.on_secondary_container
                        } else if expressive || (!selected && variant == ChipVariant::Input) {
                            theme.colors.on_surface_variant
                        } else {
                            theme.colors.primary
                        }),
                        ..Default::default()
                    }),
            );
        }
        content = content.push(
            chip.typography
                .text(chip.label, TypeScale::LabelLarge)
                .wrapping(widget::text::Wrapping::None),
        );
        if chip.dropdown && !(variant == ChipVariant::Filter && action.is_some()) {
            let arrow = Element::new(Glyph::Down);
            content = content.push(if expressive {
                widget::container(arrow).width(18).height(18).into()
            } else {
                arrow
            });
        }
        let removable = action.is_some();
        let expanded_remove = removable && chip.target_size != crate::TargetSize::Compact;
        let height = (chip.typography.style(TypeScale::LabelLarge).line_height + 12.0).max(32.0);
        let leading = if chip.avatar && variant == ChipVariant::Input {
            4.0
        } else if has_leading {
            8.0
        } else if expressive && variant == ChipVariant::Input {
            12.0
        } else {
            16.0
        };
        let body: Element<'a, Message> = if removable {
            let glyph = if variant == ChipVariant::Input {
                Glyph::Close
            } else {
                Glyph::Down
            };
            let close = Button::new(Element::new(glyph))
                .variant(ButtonVariant::Text)
                .palette(move |theme| {
                    (
                        iced::Color::TRANSPARENT,
                        if selected {
                            theme.colors.on_secondary_container
                        } else {
                            theme.colors.on_surface_variant
                        },
                    )
                })
                .height(if expanded_remove { height } else { 32. })
                .width(if expressive && !expanded_remove {
                    30
                } else {
                    32
                })
                .padding(if expressive && !expanded_remove {
                    iced::Padding::new(7.).left(4.).right(8.)
                } else {
                    iced::Padding::new(7.)
                })
                .shape_role(crate::ShapeScale::Small)
                .on_press_maybe(action)
                .on_delete_maybe(delete.clone())
                .disabled(chip.disabled)
                .target_size(chip.target_size);
            if expanded_remove {
                // Reserve the trailing slot before measuring long labels. The
                // stack pins the close button to the same edge at every width.
                // Share the available width evenly if two targets cannot fit.
                let width = if chip.width == Length::Shrink {
                    Length::Shrink
                } else {
                    Length::Fill
                };
                widget::stack![
                    widget::container(widget::container(content).clip(true))
                        .width(width)
                        .center_y(Length::Fill)
                        .padding(
                            iced::Padding::ZERO
                                .left(leading)
                                .right(chip.target_size.minimum() + gap)
                        ),
                    widget::row![
                        widget::space().width(Length::Fill),
                        widget::container(close)
                            .align_right(Length::Fill)
                            .center_y(Length::Fill)
                    ],
                ]
                .width(width)
                .into()
            } else if expressive {
                widget::row![content, close]
                    .align_y(Alignment::Center)
                    .into()
            } else {
                content.push(close).into()
            }
        } else {
            content.into()
        };
        Button::new(body)
            .target_size(chip.target_size)
            .remove_target(expanded_remove)
            .variant(if chip.elevated {
                ButtonVariant::Elevated
            } else {
                ButtonVariant::Outlined
            })
            .chip_style(selected, chip.variant == ChipVariant::Assist, recipe)
            .height(height)
            .shape_role(if chip.avatar && variant == ChipVariant::Input {
                if expressive {
                    crate::ShapeScale::Full
                } else {
                    crate::ShapeScale::Large
                }
            } else if expressive {
                crate::ShapeScale::Medium
            } else {
                crate::ShapeScale::Small
            })
            .width(chip.width)
            .padding(iced::Padding {
                top: 0.0,
                bottom: 0.0,
                left: if expanded_remove { 0.0 } else { leading },
                right: if removable {
                    0.0
                } else if chip.dropdown {
                    8.0
                } else if expressive && variant == ChipVariant::Input {
                    12.0
                } else {
                    16.0
                },
            })
            .on_press_maybe(chip.on_press)
            .on_delete_maybe(delete)
            .disabled(chip.disabled)
            .interactive_children(chip.disabled || !removable)
            .into()
    }
}
