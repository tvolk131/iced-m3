//! Windowed plain-text choices for selects and editable suggestions.
//! Keep iced's native scrollable (including the thumb and touch gestures).
//! Only rows in or near the viewport need widgets, text shaping or animations.
use super::*;
use iced::advanced::widget::operation::{Focusable, Scrollable};
use std::ops::Range;

pub(crate) fn rows<'a, Message: 'a>(
    count: usize,
    enabled: Vec<usize>,
    typography: &crate::Typography,
    build: impl Fn(usize) -> Element<'a, Message> + 'a,
) -> Element<'a, Message> {
    Element::new(Rows {
        count,
        enabled,
        estimate: (typography.style(TypeScale::BodyLarge).line_height + 24.)
            .max(tokens::size::BUTTON),
        build: Box::new(build),
        items: Vec::new(),
    })
}

struct Rows<'a, Message> {
    count: usize,
    enabled: Vec<usize>,
    estimate: f32,
    build: Box<dyn Fn(usize) -> Element<'a, Message> + 'a>,
    items: Vec<Element<'a, Message>>,
}

struct Window {
    mounted: Range<usize>,
    offset: f32,
    height: f32,
    // Estimated before first layout. Wrapped labels replace their estimate
    // with their measured height. The final entry is the scroll extent.
    tops: Vec<f32>,
    width: f32,
    estimate: f32,
    pending: Option<usize>,
    reveal_measured: bool,
}
impl Window {
    fn range(&self) -> Range<usize> {
        let len = self.tops.len() - 1;
        let start = self
            .tops
            .partition_point(|&y| y <= self.offset)
            .saturating_sub(1);
        let end = self
            .tops
            .partition_point(|&y| y < self.offset + self.height);
        start.saturating_sub(2)..(end + 2).min(len)
    }
}

// Read the actual offset after iced handles wheel, thumb, touch or keyboard
// reveal. Stop traversal at the row window, even on a 100,000-option list.
#[derive(Default)]
struct Sync {
    offset: f32,
    height: f32,
    found: bool,
    reveal_measured: bool,
    changed: bool,
}
impl Operation for Sync {
    fn scrollable(
        &mut self,
        _: Option<&widget::Id>,
        bounds: Rectangle,
        _: Rectangle,
        translation: Vector,
        _: &mut dyn Scrollable,
    ) {
        self.offset = translation.y;
        self.height = bounds.height;
    }
    fn custom(&mut self, _: Option<&widget::Id>, _: Rectangle, state: &mut dyn std::any::Any) {
        if let Some(window) = state.downcast_mut::<Window>() {
            self.found = true;
            self.reveal_measured = std::mem::take(&mut window.reveal_measured);
            window.offset = self.offset;
            window.height = self.height;
            self.changed = window.range() != window.mounted || window.pending.is_some();
        }
    }
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        if !self.found {
            visit(self);
        }
    }
}
pub(crate) fn sync<Message>(
    content: &mut Element<'_, Message>,
    tree: &mut Tree,
    layout: Layout<'_>,
    renderer: &Renderer,
) -> bool {
    let mut op = Sync::default();
    content
        .as_widget_mut()
        .operate(tree, layout, renderer, &mut op);
    if op.reveal_measured {
        // The focused row or preceding rows may wrap. Refine a jump once
        // with actual bounds before reducing the window to the new range.
        crate::focus::reveal(content, tree, layout, renderer);
        op = Sync::default();
        content
            .as_widget_mut()
            .operate(tree, layout, renderer, &mut op);
    }
    op.changed
}

// Focus operations address enabled options in logical order. Unmounted rows
// participate without a widget tree. The pending target is revealed by the
// scrollable and receives real keyboard focus at the ensuing layout.
struct Target<'a> {
    index: usize,
    pending: &'a mut Option<usize>,
}
impl Focusable for Target<'_> {
    fn is_focused(&self) -> bool {
        *self.pending == Some(self.index)
    }
    fn focus(&mut self) {
        *self.pending = Some(self.index);
    }
    fn unfocus(&mut self) {
        if self.is_focused() {
            *self.pending = None;
        }
    }
}

impl<Message> Rows<'_, Message> {
    fn mount(&mut self, tree: &mut Tree, range: Range<usize>) {
        let state = tree.state.downcast_mut::<Window>();
        let old = std::mem::replace(&mut state.mounted, range.clone());
        // A popup can reopen with a fresh tree while the same view still
        // holds the preceding window. Only reuse entries present in both.
        let mut prior = old.zip(std::mem::take(&mut tree.children)).peekable();
        let mut items = std::mem::take(&mut self.items).into_iter();
        for i in range {
            while prior.next_if(|(j, _)| *j < i).is_some() {
                items.next();
            }
            let (item, child) = if let Some((_, mut child)) = prior.next_if(|(j, _)| *j == i) {
                if let Some(item) = items.next() {
                    (item, child)
                } else {
                    let item = (self.build)(i);
                    child.diff(&item);
                    (item, child)
                }
            } else {
                let item = (self.build)(i);
                let child = Tree::new(&item);
                (item, child)
            };
            tree.children.push(child);
            self.items.push(item);
        }
    }
}

impl<Message> Widget<Message, Theme, Renderer> for Rows<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Window>()
    }
    fn state(&self) -> tree::State {
        tree::State::new(Window {
            mounted: 0..0,
            offset: 0.,
            height: 360.,
            tops: Vec::new(),
            width: 0.,
            estimate: self.estimate,
            pending: None,
            reveal_measured: false,
        })
    }
    // Reconcile retained indices on layout, once the available width is known.
    fn diff(&self, _: &mut Tree) {}
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let w = tree.state.downcast_mut::<Window>();
        let width = limits.max().width;
        if w.tops.len() != self.count + 1 || w.width != width || w.estimate != self.estimate {
            w.width = width;
            w.estimate = self.estimate;
            w.tops = (0..=self.count).map(|i| i as f32 * self.estimate).collect();
        }
        let range = w.range();
        if w.mounted != range || self.items.len() != range.len() {
            self.mount(tree, range);
        }
        let w = tree.state.downcast_mut::<Window>();
        let mut nodes = Vec::with_capacity(self.items.len());
        let mut delta = 0.;
        let limits = layout::Limits::new(Size::ZERO, Size::new(width, f32::INFINITY));
        for ((i, item), child) in w
            .mounted
            .clone()
            .zip(&mut self.items)
            .zip(&mut tree.children)
        {
            let node = item.as_widget_mut().layout(child, renderer, &limits);
            let y = w.tops[i] + delta;
            delta += node.size().height - (w.tops[i + 1] - w.tops[i]);
            w.tops[i] = y;
            let node = node.move_to((0., y));
            if w.pending == Some(i) {
                crate::focus::select(item, child, Layout::new(&node), renderer, 0);
                w.pending = None;
                w.reveal_measured = true;
            }
            nodes.push(node);
        }
        if delta != 0. {
            for y in &mut w.tops[w.mounted.end..] {
                *y += delta;
            }
        }
        layout::Node::with_children(Size::new(width, w.tops[self.count]), nodes)
    }
    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        op: &mut dyn Operation,
    ) {
        let w = tree.state.downcast_mut::<Window>();
        op.custom(None, layout.bounds(), w);
        op.traverse(&mut |op| {
            let mut virtual_rows = |range: Range<usize>, op: &mut dyn Operation| {
                let start = self.enabled.partition_point(|&i| i < range.start);
                for &i in self.enabled[start..].iter().take_while(|&&i| i < range.end) {
                    let bounds = Rectangle {
                        y: layout.bounds().y + w.tops[i],
                        height: w.tops[i + 1] - w.tops[i],
                        ..layout.bounds()
                    };
                    op.focusable(
                        None,
                        bounds,
                        &mut Target {
                            index: i,
                            pending: &mut w.pending,
                        },
                    );
                }
            };
            virtual_rows(0..w.mounted.start, op);
            for ((item, child), l) in self
                .items
                .iter_mut()
                .zip(&mut tree.children)
                .zip(layout.children())
            {
                item.as_widget_mut().operate(child, l, renderer, op);
            }
            virtual_rows(w.mounted.end..self.count, op);
        });
    }
    fn update(
        &mut self,
        t: &mut Tree,
        e: &Event,
        l: Layout<'_>,
        c: mouse::Cursor,
        r: &Renderer,
        cb: &mut dyn Clipboard,
        s: &mut Shell<'_, Message>,
        v: &Rectangle,
    ) {
        for ((item, child), l) in self.items.iter_mut().zip(&mut t.children).zip(l.children()) {
            item.as_widget_mut().update(child, e, l, c, r, cb, s, v);
        }
    }
    fn draw(
        &self,
        t: &Tree,
        r: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        l: Layout<'_>,
        c: mouse::Cursor,
        v: &Rectangle,
    ) {
        for ((item, child), l) in self.items.iter().zip(&t.children).zip(l.children()) {
            if l.bounds().intersects(v) {
                item.as_widget().draw(child, r, theme, style, l, c, v);
            }
        }
    }
    fn mouse_interaction(
        &self,
        t: &Tree,
        l: Layout<'_>,
        c: mouse::Cursor,
        v: &Rectangle,
        r: &Renderer,
    ) -> mouse::Interaction {
        self.items
            .iter()
            .zip(&t.children)
            .zip(l.children())
            .map(|((item, child), l)| item.as_widget().mouse_interaction(child, l, c, v, r))
            .max()
            .unwrap_or_default()
    }
}
