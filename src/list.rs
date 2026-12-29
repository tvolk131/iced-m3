//! Material list rows with independently interactive leading and trailing content.
use crate::{Button, ButtonVariant, Element, Theme, TypeScale, tokens};
use iced::advanced::{Widget, layout, widget::Tree};
use iced::{Color, Length, Renderer, Size, widget};

/// See the [rendered examples](crate::guide::components::list_item).
pub struct ListItem<'a, Message> {
    typography: crate::Typography,
    headline: String,
    supporting: Option<String>,
    overline: Option<String>,
    leading: Option<Element<'a, Message>>,
    trailing: Option<Element<'a, Message>>,
    action: Option<Message>,
    selected: bool,
    disabled: bool,
    width: Length,
    recipe: crate::Recipe,
    group_edges: Option<(bool, bool)>,
}
#[cfg_attr(iced_m3_doc_media, doc = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/generated/list_item-primary.md")))]
pub fn list_item<'a, Message>(headline: impl Into<String>) -> ListItem<'a, Message> {
    ListItem {
        typography: crate::Typography::default(),
        headline: headline.into(),
        supporting: None,
        overline: None,
        leading: None,
        trailing: None,
        action: None,
        selected: false,
        disabled: false,
        width: Length::Fill,
        recipe: crate::Recipe::Baseline,
        group_edges: None,
    }
}
impl<'a, Message> ListItem<'a, Message> {
    /// Use Expressive spacing and selection corners. Use [`segmented_list`]
    /// to coordinate edges across neighboring rows.
    pub fn recipe(mut self, recipe: crate::Recipe) -> Self {
        self.recipe = recipe;
        self
    }
    pub(crate) fn with_typography(mut self, typography: crate::Typography) -> Self {
        self.typography = typography;
        self
    }
    pub fn supporting_text(mut self, text: impl Into<String>) -> Self {
        self.supporting = Some(text.into());
        self
    }
    pub fn overline(mut self, text: impl Into<String>) -> Self {
        self.overline = Some(text.into());
        self
    }
    /// Icons, avatars, images or controls. Size custom content before passing it in.
    pub fn leading(mut self, content: impl Into<Element<'a, Message>>) -> Self {
        self.leading = Some(content.into());
        self
    }
    /// Interactive controls receive clicks before the row action.
    pub fn trailing(mut self, content: impl Into<Element<'a, Message>>) -> Self {
        self.trailing = Some(content.into());
        self
    }
    pub fn on_press(mut self, message: Message) -> Self {
        self.action = Some(message);
        self
    }
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
    /// Disables the row and its child controls. A row without an action is simply static.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }
}
impl<'a, Message: Clone + 'a> From<ListItem<'a, Message>> for Element<'a, Message> {
    fn from(item: ListItem<'a, Message>) -> Self {
        let disabled = item.disabled;
        let selected = item.selected;
        let expressive = item.recipe == crate::Recipe::Expressive;
        let segmented = item.group_edges.is_some();
        let line_heights = [
            item.overline.as_ref().map(|_| TypeScale::LabelSmall),
            Some(TypeScale::BodyLarge),
            item.supporting.as_ref().map(|_| TypeScale::BodyMedium),
        ]
        .map(|role| role.map(|role| item.typography.style(role).line_height));
        let text_index = usize::from(item.leading.is_some());
        let color = move |theme: &Theme, supporting: bool| {
            if disabled {
                crate::theme::alpha(theme.colors.on_surface, 0.38)
            } else if selected {
                theme.colors.on_secondary_container
            } else if supporting {
                theme.colors.on_surface_variant
            } else {
                theme.colors.on_surface
            }
        };
        let mut text = widget::Column::new().width(Length::Fill);
        if let Some(overline) = item.overline {
            text = text.push(item.typography.text(overline, TypeScale::LabelSmall).style(
                move |theme| widget::text::Style {
                    color: Some(color(theme, true)),
                },
            ));
        }
        text = text.push(
            item.typography
                .text(item.headline, TypeScale::BodyLarge)
                .style(move |theme| widget::text::Style {
                    color: Some(color(theme, false)),
                }),
        );
        if let Some(supporting) = item.supporting {
            text = text.push(
                item.typography
                    .text(supporting, TypeScale::BodyMedium)
                    .style(move |theme| widget::text::Style {
                        color: Some(color(theme, true)),
                    }),
            );
        }
        let mut row = widget::Row::new()
            .padding([if expressive { 10 } else { 8 }, 16])
            .width(Length::Fill)
            .spacing(if expressive { 12 } else { 16 })
            .align_y(iced::Alignment::Center);
        if let Some(leading) = item.leading {
            row = row.push(leading);
        }
        row = row.push(text);
        if let Some(trailing) = item.trailing {
            row = row.push(trailing);
        }
        let body = Element::new(ListRow {
            content: row.into(),
            text_index,
            line_heights,
        });
        let button = Button::new(body)
            .minimum_height(row_minimum(line_heights.iter().flatten().count()))
            .variant(ButtonVariant::Text)
            .radius(0.0)
            .padding(0)
            .width(item.width)
            .palette(move |theme| {
                (
                    if selected {
                        theme.colors.secondary_container
                    } else if segmented {
                        theme.colors.surface
                    } else {
                        Color::TRANSPARENT
                    },
                    if disabled {
                        crate::theme::alpha(theme.colors.on_surface, 0.38)
                    } else if expressive && selected {
                        theme.colors.on_secondary_container
                    } else {
                        theme.colors.on_surface_variant
                    },
                )
            })
            .on_press_maybe(if disabled { None } else { item.action })
            .interactive_children(disabled);
        if expressive {
            let (first, last) = item.group_edges.unwrap_or_default();
            button
                .collection_item(selected, crate::ShapeScale::Large, first, last)
                .into()
        } else {
            button.into()
        }
    }
}

/// A group of Expressive rows separated by 2px gaps. The first and last
/// outside corners and all selected corners use the large shape role.
/// Place on a contrasting container so the gaps remain visible. Selection
/// belongs to the caller and may include any number of rows.
pub fn segmented_list<'a, Message: Clone + 'a>(
    items: impl IntoIterator<Item = ListItem<'a, Message>>,
) -> widget::Column<'a, Message, Theme> {
    let items: Vec<_> = items.into_iter().collect();
    let count = items.len();
    widget::Column::with_children(items.into_iter().enumerate().map(|(index, mut item)| {
        item.recipe = crate::Recipe::Expressive;
        item.group_edges = Some((index == 0, index + 1 == count));
        item.into()
    }))
    .width(Length::Fill)
    .spacing(2)
}

fn row_minimum(lines: usize) -> f32 {
    match lines {
        0 | 1 => tokens::size::LIST_ONE_LINE,
        2 => tokens::size::LIST_TWO_LINE,
        _ => tokens::size::LIST_THREE_LINE,
    }
}

// The native row allocates side slots before wrapping the text column. Keep
// that layout for input, operations and overlays as well as drawing.
struct ListRow<'a, Message> {
    content: Element<'a, Message>,
    text_index: usize,
    line_heights: [Option<f32>; 3],
}

impl<Message> Widget<Message, Theme, Renderer> for ListRow<'_, Message> {
    crate::widget_delegate::delegate!(
        Message,
        content,
        [
            children,
            diff,
            size,
            operate,
            update,
            draw,
            mouse_interaction,
            overlay
        ]
    );

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let row = self
            .content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits);
        let text = row.children()[self.text_index].children();
        let lines: usize = text
            .iter()
            .zip(self.line_heights.into_iter().flatten())
            .map(|(slot, height)| (slot.size().height / height).round().clamp(1., 3.) as usize)
            .sum();
        let tall = lines >= 3 || row.size().height >= tokens::size::LIST_THREE_LINE;
        if !tall && lines == text.len() {
            // The outer button already centers compact rows at their slot minimum.
            return row;
        }
        let content_height = row
            .children()
            .iter()
            .map(|node| node.size().height)
            .fold(0., f32::max);
        let inset = if tall { 12.0 } else { 8.0 };
        let height = row_minimum(lines).max(content_height + 2.0 * inset);
        let size = limits.resolve(
            Length::Fill,
            Length::Shrink,
            Size::new(row.size().width, height),
        );
        let top = inset.min((size.height - content_height).max(0.0) / 2.0);
        let children = row
            .children()
            .iter()
            .cloned()
            .map(|mut node| {
                let y = if tall {
                    top
                } else {
                    (size.height - node.size().height).max(0.0) / 2.0
                };
                node.move_to_mut((node.bounds().x, y));
                node
            })
            .collect();
        layout::Node::with_children(size, children)
    }
}

/// A transparent list provides grouping and vertical padding; compose dividers
/// between items. This returns a native container: use its `.style(...)` builder
/// for an explicit background color or gradient.
/// See the [component showcase](crate::guide::components::list_item) for rendered family examples.
pub fn list<'a, Message: 'a>(
    items: impl IntoIterator<Item = Element<'a, Message>>,
) -> widget::Container<'a, Message, Theme> {
    widget::container(widget::Column::with_children(items).width(Length::Fill))
        .padding([8, 0])
        .width(Length::Fill)
        .style(|theme: &Theme| widget::container::Style {
            text_color: Some(theme.colors.on_surface),
            ..Default::default()
        })
}
