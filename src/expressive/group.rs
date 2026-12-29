use crate::{Button, Theme};
use iced::advanced::{
    Clipboard, Layout, Shell, Widget, layout, overlay, renderer,
    widget::{Operation, Tree},
};
use iced::{Event, Length, Point, Rectangle, Renderer, Size, Vector, mouse};

pub(super) struct Group<'a, Message> {
    pub buttons: Vec<Button<'a, Message>>,
    pub width: Length,
    pub spacing: f32,
    pub ratio: f32,
}
impl<'a, Message: Clone + 'a> Widget<Message, Theme, Renderer> for Group<'a, Message> {
    fn size(&self) -> Size<Length> {
        Size::new(self.width, Length::Shrink)
    }
    fn children(&self) -> Vec<Tree> {
        self.buttons
            .iter()
            .map(|b| Tree::new(b as &dyn Widget<Message, Theme, Renderer>))
            .collect()
    }
    fn diff(&self, tree: &mut Tree) {
        tree.diff_children_custom(
            &self.buttons,
            |tree, button| tree.diff(button as &dyn Widget<Message, Theme, Renderer>),
            |button| Tree::new(button as &dyn Widget<Message, Theme, Renderer>),
        );
    }
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let count = self.buttons.len();
        if count == 0 {
            return layout::Node::new(Size::ZERO);
        }
        let limits = limits.width(self.width);
        let spacing = self.spacing.min(limits.max().width / count as f32);
        let gap = spacing * count.saturating_sub(1) as f32;
        let available = (limits.max().width - gap).max(0.0);
        let mut widths = if self.width == Length::Shrink || !available.is_finite() {
            let measure = limits.loose().width(Length::Shrink);
            let mut widths: Vec<f32> = self
                .buttons
                .iter_mut()
                .zip(&mut tree.children)
                .map(|(button, state)| {
                    button.group_compression(0.0, 0.0);
                    button.layout(state, renderer, &measure).size().width
                })
                .collect();
            // Preserve equal resting widths when a fill group is measured
            // without a finite parent width, e.g. in a horizontal scrollable.
            if self.width != Length::Shrink {
                let widest = widths.iter().copied().fold(0.0, f32::max);
                widths.fill(widest);
            }
            let total: f32 = widths.iter().sum();
            let target = total
                .min(available)
                .max((limits.min().width - gap).max(0.0));
            if target != total {
                // Leave compact neighbors up to one standard icon slot when
                // mixing target sizes. All-compact groups scale as before.
                let has_minimum = self.buttons.iter().any(|b| b.minimum_target() > 0.0);
                let minimum = |button: &Button<'_, Message>, width: f32| {
                    if has_minimum && button.minimum_target() == 0.0 {
                        width.min(crate::ButtonSize::Small.icon_button_icon_size())
                    } else {
                        button.minimum_target()
                    }
                };
                let reserved: f32 = self
                    .buttons
                    .iter()
                    .zip(&widths)
                    .map(|(b, &width)| minimum(b, width))
                    .sum();
                for (button, width) in self.buttons.iter().zip(&mut widths) {
                    let min = minimum(button, *width);
                    *width = if target < reserved {
                        min * (target / reserved)
                    } else if total > reserved {
                        min + (*width - min) * ((target - reserved) / (total - reserved))
                    } else {
                        min + (target - reserved) / count as f32
                    };
                }
            }
            widths
        } else {
            vec![available / count as f32; count]
        };
        let mut compressed = vec![(0.0, 0.0); count];
        if self.ratio > 0.0 && count > 1 {
            self.deform(tree, &mut widths, &mut compressed);
        }
        let mut x = 0.0;
        let mut height: f32 = 0.0;
        let mut nodes = Vec::with_capacity(count);
        for (((button, state), width), compression) in self
            .buttons
            .iter_mut()
            .zip(&mut tree.children)
            .zip(widths)
            .zip(compressed)
        {
            button.group_compression(compression.0, compression.1);
            let node = button
                .layout(
                    state,
                    renderer,
                    &layout::Limits::new(
                        Size::new(width.max(0.0), 0.0),
                        Size::new(width.max(0.0), limits.max().height),
                    ),
                )
                .move_to(Point::new(x, 0.0));
            height = height.max(node.size().height);
            nodes.push(node);
            x += width + spacing;
        }
        layout::Node::with_children(Size::new((x - spacing).max(0.0), height), nodes)
    }
    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        op: &mut dyn Operation,
    ) {
        op.container(None, layout.bounds());
        op.traverse(&mut |op| {
            for ((b, t), l) in self
                .buttons
                .iter_mut()
                .zip(&mut tree.children)
                .zip(layout.children())
            {
                b.operate(t, l, renderer, op);
            }
        });
    }
    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let mut resized = false;
        for ((b, t), l) in self
            .buttons
            .iter_mut()
            .zip(&mut tree.children)
            .zip(layout.children())
        {
            let before = Button::<Message>::press_amount(t);
            b.update(t, event, l, cursor, renderer, clipboard, shell, viewport);
            resized |= before != Button::<Message>::press_amount(t);
        }
        if resized && self.ratio > 0.0 {
            shell.invalidate_layout();
            shell.request_redraw();
        }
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
        for ((b, t), l) in self
            .buttons
            .iter()
            .zip(&tree.children)
            .zip(layout.children())
        {
            b.draw(t, renderer, theme, style, l, cursor, viewport);
        }
    }
    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.buttons
            .iter()
            .zip(&tree.children)
            .zip(layout.children())
            .map(|((b, t), l)| b.mouse_interaction(t, l, cursor, viewport, renderer))
            .max()
            .unwrap_or_default()
    }
    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let overlays: Vec<_> = self
            .buttons
            .iter_mut()
            .zip(&mut tree.children)
            .zip(layout.children())
            .filter_map(|((b, t), l)| b.overlay(t, l, renderer, viewport, translation))
            .collect();
        (!overlays.is_empty()).then(|| overlay::Group::with_children(overlays).overlay())
    }
}

impl<Message> Group<'_, Message> {
    fn deform(&self, tree: &Tree, widths: &mut [f32], compressed: &mut [(f32, f32)]) {
        let count = widths.len();
        // Limit the destination, not the animated value: clamping each frame to
        // the resting target removes overshoot and delays visible release motion.
        let compression_limits: Vec<f32> = self
            .buttons
            .iter()
            .zip(widths.iter())
            .map(|(b, width)| {
                b.compression_limit()
                    .min(width * 0.5)
                    .min((width - b.minimum_target()).max(0.0))
            })
            .collect();
        let mut growth = vec![0.0; count];
        for (i, growth) in growth.iter_mut().enumerate() {
            let neighbors = usize::from(i > 0) + usize::from(i + 1 < count);
            let mut target = widths[i] * self.ratio / neighbors as f32;
            for j in [i.checked_sub(1), (i + 1 < count).then_some(i + 1)]
                .into_iter()
                .flatten()
            {
                target = target.min(compression_limits[j]);
            }
            *growth = target * Button::<Message>::press_amount(&tree.children[i]);
        }
        // Opposing requests at a shared edge cancel. Resolve all edges together
        // so interrupted neighbor animations do not change each other's targets
        // or depend on iteration order. A negative value retains release rebound.
        let transfers: Vec<f32> = growth.windows(2).map(|g| g[0] - g[1]).collect();
        let mut donated = vec![0.0_f32; count];
        for (i, &transfer) in transfers.iter().enumerate() {
            donated[if transfer >= 0.0 { i + 1 } else { i }] += transfer.abs();
        }
        // Only actual lack of space may constrain a spring. Spare padding on
        // the other side permits the normal overshoot without squeezing labels.
        // Simultaneous transfers share this budget proportionally.
        let scales: Vec<f32> = self
            .buttons
            .iter()
            .zip(donated)
            .zip(widths.iter())
            .map(|((button, donated), &width)| {
                if donated > 0.0 {
                    (button
                        .compression_capacity()
                        .min((width - button.minimum_target()).max(0.0))
                        / donated)
                        .min(1.0)
                } else {
                    1.0
                }
            })
            .collect();
        for (i, transfer) in transfers.into_iter().enumerate() {
            let donor = if transfer >= 0.0 { i + 1 } else { i };
            let transfer = transfer * scales[donor];
            widths[i] += transfer;
            widths[i + 1] -= transfer;
            if transfer >= 0.0 {
                compressed[i + 1].0 += transfer;
            } else {
                compressed[i].1 -= transfer;
            }
        }
    }
}
