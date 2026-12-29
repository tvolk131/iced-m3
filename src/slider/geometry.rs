//! The axis always increases toward the maximum. For a vertical slider the
//! coordinate is -y, so handle ordering and stop selection are unchanged.
use super::*;

#[derive(Clone, Copy)]
pub(super) struct Axis {
    pub start: f32,
    pub span: f32,
    pub center: f32,
    pub vertical: bool,
    pub target: Rectangle,
}

impl Axis {
    pub fn coordinate(self, point: Point) -> f32 {
        if self.vertical { -point.y } else { point.x }
    }
    pub fn point(self, at: f32) -> Point {
        if self.vertical {
            Point::new(self.center, -at)
        } else {
            Point::new(at, self.center)
        }
    }
    pub fn area(self, from: f32, to: f32, thickness: f32) -> Rectangle {
        let length = (to - from).max(0.);
        let start = self.center - thickness / 2.;
        if self.vertical {
            Rectangle::new(Point::new(start, -to), Size::new(thickness, length))
        } else {
            Rectangle::new(Point::new(from, start), Size::new(length, thickness))
        }
    }
}

impl<'a, Message: 'a, const N: usize> Control<'a, Message, N> {
    pub(super) fn positions(&self, axis: Axis) -> [f32; N] {
        self.values()
            .map(|v| axis.start + axis.span * self.scale.fraction(v))
    }

    // Leave 10px on each side for the Expressive keyboard focus outline.
    fn thickness(&self) -> f32 {
        if self.expressive() {
            self.slider_size().handle_height() + 20.
        } else {
            tokens::size::SLIDER_TARGET
        }
    }

    fn label_role(&self) -> TypeScale {
        if self.expressive() {
            TypeScale::LabelLarge
        } else {
            TypeScale::LabelMedium
        }
    }

    pub(super) fn label_height(&self) -> f32 {
        let line = self.typography.style(self.label_role()).line_height;
        if self.expressive() {
            (line + 24.).max(44.)
        } else {
            (line + 12.).max(tokens::size::SLIDER_LABEL)
        }
    }

    pub(super) fn dimensions(&self) -> Size<Length> {
        if self.vertical() {
            Size::new(self.width.unwrap_or(Length::Shrink), self.height)
        } else {
            let extra = if !self.labeled {
                0.
            } else if self.expressive() {
                self.label_height() + 4.
            } else {
                tokens::size::SLIDER_LABEL_SPACE + self.label_height() - tokens::size::SLIDER_LABEL
            };
            Size::new(
                self.width.unwrap_or(Length::Fill),
                (self.thickness() + extra).into(),
            )
        }
    }

    pub(super) fn axis(&self, bounds: Rectangle) -> Axis {
        let vertical = self.vertical();
        let mut target = bounds;
        let (origin, length, center) = if vertical {
            target.width = target.width.min(self.thickness());
            (
                -(target.y + target.height),
                target.height,
                target.center_x(),
            )
        } else {
            target.height = target.height.min(self.thickness());
            target.y += bounds.height - target.height;
            (target.x, target.width, target.center_y())
        };
        let inset = (tokens::size::SLIDER_TARGET / 2.).min(length / 2.);
        Axis {
            start: origin + inset,
            span: (length - 2. * inset).max(0.),
            center,
            vertical,
            target,
        }
    }

    fn content(&self) -> impl Iterator<Item = &Element<'a, Message>> {
        // Skip text formatting, widget construction, tree nodes and layout
        // entirely for unlabeled sliders. Reuse the shaped text when drawing.
        let bubbles = self.labeled.then(|| {
            self.bubbles.get_or_init(|| {
                let values = self.values();
                std::array::from_fn(|i| {
                    let label = match &self.labels {
                        Some(labels) => labels[i].clone(),
                        None => format!("{:.2}", values[i])
                            .trim_end_matches('0')
                            .trim_end_matches('.')
                            .to_owned(),
                    };
                    self.typography
                        .text(label, self.label_role())
                        .wrapping(iced::widget::text::Wrapping::None)
                        .into()
                })
            })
        });
        bubbles
            .into_iter()
            .flatten()
            .chain(self.icon.iter().filter(|_| self.icon_size().is_some()))
    }

    pub(super) fn children(&self) -> Vec<Tree> {
        self.content().map(Tree::new).collect()
    }
    pub(super) fn diff(&self, tree: &mut Tree) {
        let mut count = 0;
        for child in self.content() {
            if let Some(node) = tree.children.get_mut(count) {
                node.diff(child);
            } else {
                tree.children.push(Tree::new(child));
            }
            count += 1;
        }
        tree.children.truncate(count);
        let state = tree.state.downcast_mut::<State<N>>();
        if !self.enabled() {
            *state = State::new(self.vertical());
        } else if state.vertical != self.vertical() {
            // A pointer held over the old axis must not commit a new value.
            state.drag = None;
            state.vertical = self.vertical();
        }
    }

    pub(super) fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let dimensions = self.dimensions();
        let vertical = self.vertical();
        let limits = limits.width(dimensions.width).height(dimensions.height);
        let thickness = self.thickness();
        let mut natural = if vertical {
            Size::new(thickness, 160.)
        } else {
            Size::new(160., thickness)
        };
        let mut nodes = Vec::with_capacity(tree.children.len());
        if self.labeled {
            let budget = if vertical {
                limits.max().width - thickness - 4.
            } else {
                limits.max().width
            };
            let padding = if self.expressive() { 32. } else { 16. };
            let label_limits = layout::Limits::new(
                Size::ZERO,
                Size::new((budget - padding).max(0.), self.label_height()),
            );
            let mut width: f32 = 48.;
            for (bubble, node) in self
                .bubbles
                .get_mut()
                .unwrap()
                .iter_mut()
                .zip(&mut tree.children)
            {
                let text = bubble.as_widget_mut().layout(node, renderer, &label_limits);
                width = width.max(text.size().width + padding);
                nodes.push(text);
            }
            if vertical {
                natural.width += width + 4.;
            }
        }
        if let Some(size) = self.icon_size()
            && let Some(icon) = &mut self.icon
        {
            let slot = Size::new(size, size);
            nodes.push(icon.as_widget_mut().layout(
                &mut tree.children[nodes.len()],
                renderer,
                &layout::Limits::new(slot, slot),
            ));
        }
        let size = limits.resolve(dimensions.width, dimensions.height, natural);
        layout::Node::with_children(size, nodes)
    }

    pub(super) fn operate(&self, tree: &mut Tree, layout: Layout<'_>, op: &mut dyn Operation) {
        if self.enabled() {
            let state = tree.state.downcast_mut::<State<N>>();
            let bounds = layout.bounds();
            let axis = self.axis(bounds);
            let positions = self.positions(axis);
            for (i, handle) in state.handles.iter_mut().enumerate() {
                let target = if self.expressive() {
                    let center = positions[i];
                    axis.area(center - 24., center + 24., self.thickness())
                        .intersection(&bounds)
                        .unwrap_or(bounds)
                } else {
                    bounds
                };
                let id = handle.focus.id.clone();
                op.focusable(Some(&id), target, &mut handle.focus);
            }
        }
    }
}
