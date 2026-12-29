//! Change the icon/label arrangement during layout without rebuilding the
//! destination buttons. Keyboard focus stays on the same destination.
use super::*;
use iced::{
    Rectangle, Renderer, Size,
    advanced::{
        Layout, Widget, layout, renderer,
        widget::{Operation, Tree},
    },
    mouse,
};

#[derive(Clone, Copy)]
pub(super) enum Arrangement {
    Bar {
        horizontal: Option<bool>,
        count: usize,
    },
    Rail {
        expanded: bool,
    },
}

pub(super) fn destination<'a, Value: 'a, Message: Clone + 'a>(
    item: NavigationItem<'a, Value, Message>,
    selected: bool,
    handler: Option<Rc<dyn Fn(Value) -> Message + 'a>>,
    arrangement: Arrangement,
    typography: &crate::Typography,
) -> Element<'a, Message> {
    let handler = handler.filter(|_| !item.disabled);
    let enabled = handler.is_some();
    let expanded = matches!(arrangement, Arrangement::Rail { expanded: true });
    let role = if expanded {
        TypeScale::LabelLarge
    } else {
        TypeScale::LabelMedium
    };
    let artwork = if selected {
        item.selected_icon.unwrap_or(item.icon)
    } else {
        item.icon
    };
    let icon = widget::container(artwork).center_x(24).center_y(24);
    let icon = if let Some(count) = item.badge {
        widget::stack![
            widget::container(icon).center_x(40).center_y(32),
            widget::container(crate::components::badge_with_typography(count, typography))
                .align_right(Length::Fill)
                .align_top(Length::Fill)
        ]
        .into()
    } else {
        icon.into()
    };
    let label = if matches!(arrangement, Arrangement::Bar { .. }) {
        let style = typography.style(role);
        Element::new(
            crate::app_bar::title::Title::new(item.label, style.size, style.line_height, true)
                .font(style.font)
                .shrink(),
        )
    } else {
        typography
            .text(item.label, role)
            .align_x(if expanded {
                iced::Alignment::Start
            } else {
                iced::Alignment::Center
            })
            .into()
    };
    let body = Item {
        icon,
        label,
        arrangement,
        selected,
        enabled,
    };
    Button::new(Element::new(body))
        .variant(ButtonVariant::Text)
        .width(Length::Fill)
        .padding(0)
        .radius(tokens::shape::FULL)
        .palette(move |theme| {
            (
                Color::TRANSPARENT,
                if selected {
                    theme.colors.secondary
                } else {
                    theme.colors.on_surface_variant
                },
            )
        })
        .feedback_bounds(|l| l.child(0).child(0).bounds())
        .on_select(item.value, handler)
        .into()
}

// The first node is the visible indicator and state layer. The parent button
// owns the entire target, including the space around the indicator.
struct Item<'a, Message> {
    icon: Element<'a, Message>,
    label: Element<'a, Message>,
    arrangement: Arrangement,
    selected: bool,
    enabled: bool,
}
impl<Message> Widget<Message, Theme, Renderer> for Item<'_, Message> {
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.icon), Tree::new(&self.label)]
    }
    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&[&self.icon, &self.label]);
    }
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let width = limits.max().width;
        let expanded = matches!(self.arrangement, Arrangement::Rail { expanded: true });
        let horizontal = match self.arrangement {
            Arrangement::Bar { horizontal, count } => {
                horizontal.unwrap_or(width * count as f32 >= 600.)
            }
            Arrangement::Rail { expanded } => expanded,
        };
        let icon =
            self.icon
                .as_widget_mut()
                .layout(&mut tree.children[0], renderer, &limits.loose());
        let gap = if expanded { 8. } else { 4. };
        let inset = if expanded { 16. } else { 0. };
        let available = if horizontal {
            width - 2. * inset - 32. - icon.size().width - gap
        } else {
            width - 8.
        };
        let label = self.label.as_widget_mut().layout(
            &mut tree.children[1],
            renderer,
            &limits.loose().max_width(available.max(0.)),
        );
        let i = icon.size();
        let l = label.size();
        let height = if horizontal {
            (l.height + 16.).max(64.)
        } else {
            (32. + 4. + l.height + 12.).max(64.)
        };
        let size = limits.resolve(Length::Fill, Length::Shrink, Size::new(width, height));
        let center = size.height / 2.;
        let (indicator, icon, label) = if horizontal {
            let w = (32. + i.width + gap + l.width).min(width);
            let h = (l.height + 16.)
                .max(if expanded { 56. } else { 40. })
                .min(size.height);
            let x = if expanded {
                inset.min(width - w)
            } else {
                (width - w) / 2.
            };
            let start = x + ((w - i.width - gap - l.width) / 2.).max(0.);
            (
                layout::Node::new(Size::new(w, h)).move_to((x, center - h / 2.)),
                icon.move_to((start, center - i.height / 2.)),
                label.move_to((start + i.width + gap, center - l.height / 2.)),
            )
        } else {
            let w = width.min(56.);
            let y = (center - (36. + l.height) / 2.).max(0.);
            (
                layout::Node::new(Size::new(w, 32.)).move_to(((width - w) / 2., y)),
                icon.move_to(((width - i.width) / 2., y + 16. - i.height / 2.)),
                label.move_to(((width - l.width) / 2., y + 36.)),
            )
        };
        layout::Node::with_children(size, vec![indicator, icon, label])
    }
    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        op: &mut dyn Operation,
    ) {
        self.icon
            .as_widget_mut()
            .operate(&mut tree.children[0], layout.child(1), renderer, op);
        self.label
            .as_widget_mut()
            .operate(&mut tree.children[1], layout.child(2), renderer, op);
    }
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
        let c = theme.colors;
        if self.selected {
            renderer.fill_quad(
                renderer::Quad {
                    bounds: layout.child(0).bounds(),
                    border: Border {
                        radius: theme.shapes.corners(crate::ShapeScale::Full),
                        ..Default::default()
                    },
                    ..Default::default()
                },
                c.secondary_container,
            );
        }
        let icon_style = renderer::Style {
            text_color: if self.enabled && self.selected {
                c.on_secondary_container
            } else {
                style.text_color
            },
        };
        self.icon.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            &icon_style,
            layout.child(1),
            cursor,
            viewport,
        );
        self.label.as_widget().draw(
            &tree.children[1],
            renderer,
            theme,
            style,
            layout.child(2),
            cursor,
            viewport,
        );
    }
}
