//! Connected outlined buttons with application-owned single or multiple selection.
use crate::{Button, ButtonVariant, Element, Theme, TypeScale, theme::alpha, tokens};
use iced::advanced::{Layout, Widget, layout, renderer, widget::Tree};
use iced::{Border, Color, Length, Rectangle, Renderer, Size, mouse, widget};
use std::rc::Rc;

/// Single-selection clicks keep one value selected; multiple selection may be empty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SegmentSelection<Value> {
    Single(Option<Value>),
    Multiple(Vec<Value>),
}
impl<Value: PartialEq> SegmentSelection<Value> {
    pub fn contains(&self, value: &Value) -> bool {
        match self {
            Self::Single(current) => current.as_ref() == Some(value),
            Self::Multiple(values) => values.contains(value),
        }
    }

    fn toggled(&self, value: &Value) -> Self
    where
        Value: Clone,
    {
        match self {
            Self::Single(_) => Self::Single(Some(value.clone())),
            Self::Multiple(values) => {
                let mut next = values.clone();
                if self.contains(value) {
                    next.retain(|current| current != value);
                } else {
                    next.push(value.clone());
                }
                Self::Multiple(next)
            }
        }
    }
}
pub struct Segment<'a, Value, Message> {
    value: Value,
    label: String,
    icon: Option<Element<'a, Message>>,
    disabled: bool,
}
impl<'a, Value, Message> Segment<'a, Value, Message> {
    pub fn new(value: Value, label: impl Into<String>) -> Self {
        Self {
            value,
            label: label.into(),
            icon: None,
            disabled: false,
        }
    }
    /// Passive content, displayed in an 18px slot. Selection replaces it with a check.
    pub fn icon(mut self, icon: impl Into<Element<'a, Message>>) -> Self {
        self.icon = Some(icon.into());
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}
/// See the [rendered examples](crate::guide::components::segmented_buttons).
pub struct SegmentedButtons<'a, Value, Message> {
    typography: crate::Typography,
    items: Vec<Segment<'a, Value, Message>>,
    selection: SegmentSelection<Value>,
    on_change: Option<Rc<dyn Fn(SegmentSelection<Value>) -> Message + 'a>>,
    disabled: bool,
    width: Length,
}
#[cfg_attr(iced_m3_doc_media, doc = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/generated/segmented_buttons-primary.md")))]
pub fn segmented_buttons<'a, Value, Message>(
    items: impl IntoIterator<Item = Segment<'a, Value, Message>>,
    selection: SegmentSelection<Value>,
) -> SegmentedButtons<'a, Value, Message> {
    SegmentedButtons {
        typography: crate::Typography::default(),
        items: items.into_iter().collect(),
        selection,
        on_change: None,
        disabled: false,
        width: Length::Shrink,
    }
}
impl<'a, Value, Message> SegmentedButtons<'a, Value, Message> {
    pub(crate) fn with_typography(mut self, typography: crate::Typography) -> Self {
        self.typography = typography;
        self
    }
    pub fn on_change(mut self, handler: impl Fn(SegmentSelection<Value>) -> Message + 'a) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// `Fill` distributes equal widths. Keep labels short or provide horizontal scrolling.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }
}
impl<'a, Value: Clone + PartialEq + 'a, Message: Clone + 'a>
    From<SegmentedButtons<'a, Value, Message>> for Element<'a, Message>
{
    fn from(group: SegmentedButtons<'a, Value, Message>) -> Self {
        let active = group
            .items
            .iter()
            .filter(|i| !i.disabled)
            .position(|i| group.selection.contains(&i.value))
            .unwrap_or(0);
        let count = group.items.len();
        let enabled = !group.disabled && group.on_change.is_some();
        let disabled: Vec<_> = group
            .items
            .iter()
            .map(|item| !enabled || item.disabled)
            .collect();
        let selection = Rc::new(group.selection);
        let children = group.items.into_iter().enumerate().map(|(index, item)| {
            let selected = selection.contains(&item.value);
            let make = group
                .on_change
                .clone()
                .filter(|_| !disabled[index])
                .map(|handler| {
                    let selection = selection.clone();
                    move || handler(selection.toggled(&item.value))
                });
            let mark: Element<'a, Message> = if selected {
                Element::new(Check)
            } else {
                item.icon.unwrap_or_else(|| {
                    widget::space()
                        .width(tokens::size::SEGMENT_ICON)
                        .height(tokens::size::SEGMENT_ICON)
                        .into()
                })
            };
            let content = widget::row![
                widget::container(mark)
                    .center_x(tokens::size::SEGMENT_ICON)
                    .center_y(tokens::size::SEGMENT_ICON),
                group
                    .typography
                    .text(item.label, TypeScale::LabelLarge)
                    .wrapping(widget::text::Wrapping::None)
            ]
            .spacing(8)
            .align_y(iced::Alignment::Center);
            Button::new(content)
                .variant(ButtonVariant::Text)
                .height(
                    (group.typography.style(TypeScale::LabelLarge).line_height + 20.0)
                        .max(tokens::size::SEGMENT),
                )
                .padding([10, 12])
                .width(if group.width == Length::Shrink {
                    Length::Shrink
                } else {
                    Length::Fill
                })
                .segment_style(
                    selected,
                    iced::border::Radius {
                        top_left: if index == 0 { 20.0 } else { 0.0 },
                        bottom_left: if index == 0 { 20.0 } else { 0.0 },
                        top_right: if index + 1 == count { 20.0 } else { 0.0 },
                        bottom_right: if index + 1 == count { 20.0 } else { 0.0 },
                    },
                )
                .corner_roles([
                    if index == 0 {
                        crate::ShapeScale::LargeIncreased
                    } else {
                        crate::ShapeScale::None
                    },
                    if index + 1 == count {
                        crate::ShapeScale::LargeIncreased
                    } else {
                        crate::ShapeScale::None
                    },
                    if index + 1 == count {
                        crate::ShapeScale::LargeIncreased
                    } else {
                        crate::ShapeScale::None
                    },
                    if index == 0 {
                        crate::ShapeScale::LargeIncreased
                    } else {
                        crate::ShapeScale::None
                    },
                ])
                .on_press_with_maybe(make)
                .into()
        });
        crate::focus::group_with_active(
            Element::new(Outline {
                content: widget::Row::with_children(children)
                    .width(group.width)
                    .into(),
                disabled,
            }),
            active,
        )
    }
}
struct Outline<'a, Message> {
    content: Element<'a, Message>,
    disabled: Vec<bool>,
}
impl<Message: Clone> Widget<Message, Theme, Renderer> for Outline<'_, Message> {
    crate::widget_delegate::delegate!(
        Message,
        content,
        [
            children,
            diff,
            size,
            layout,
            operate,
            update,
            mouse_interaction
        ]
    );

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        use iced::advanced::Renderer as _;
        let bounds = layout.bounds();
        let Some(clip) = bounds.intersection(viewport) else {
            return;
        };
        renderer.with_layer(clip, |renderer| {
            self.content.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                layout,
                cursor,
                &clip,
            );
        });
        // Child buttons have their own renderer layers. Put the shared outline
        // in a subsequent layer so selected backgrounds cannot cover it.
        renderer.with_layer(clip, |renderer| {
            if self.disabled.is_empty() {
                return;
            }
            let outline = if self.disabled.iter().all(|disabled| *disabled) {
                alpha(theme.colors.on_surface, 0.12)
            } else {
                theme.colors.outline
            };
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border: Border {
                        radius: theme.shapes.corners(crate::ShapeScale::LargeIncreased),
                        width: 1.0,
                        color: outline,
                    },
                    ..Default::default()
                },
                Color::TRANSPARENT,
            );
            for (index, child) in layout.children().enumerate().skip(1) {
                renderer.fill_quad(
                    renderer::Quad {
                        bounds: Rectangle {
                            x: child.bounds().x - 0.5,
                            y: bounds.y,
                            width: 1.0,
                            height: bounds.height,
                        },
                        ..Default::default()
                    },
                    if self.disabled[index - 1] && self.disabled[index] {
                        alpha(theme.colors.on_surface, 0.12)
                    } else {
                        theme.colors.outline
                    },
                );
            }
        });
    }
}
struct Check;
impl<Message> Widget<Message, Theme, Renderer> for Check {
    fn size(&self) -> Size<Length> {
        Size::new(
            Length::Fixed(tokens::size::SEGMENT_ICON),
            Length::Fixed(tokens::size::SEGMENT_ICON),
        )
    }
    fn layout(&mut self, _: &mut Tree, _: &Renderer, limits: &layout::Limits) -> layout::Node {
        layout::Node::new(limits.resolve(18.0, 18.0, Size::new(18.0, 18.0)))
    }
    fn draw(
        &self,
        _: &Tree,
        renderer: &mut Renderer,
        _: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        use iced::advanced::svg::{Handle, Renderer as _};
        let Some(clip) = layout.bounds().intersection(viewport) else {
            return;
        };
        static HANDLE: std::sync::OnceLock<Handle> = std::sync::OnceLock::new();
        let handle = HANDLE.get_or_init(|| Handle::from_memory(b"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 18 18'><path d='M3 9 L7 13 L15 5' fill='none' stroke='black' stroke-width='2'/></svg>".as_slice()));
        renderer.draw_svg(
            crate::icon::tinted(handle.clone(), style.text_color),
            layout.bounds(),
            clip,
        );
    }
}
