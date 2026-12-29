//! A real focus stop above the scrollable. The host supplies its resolved
//! geometry so clipping, detached margins and drag limits agree.
use super::*;
use iced::{Point, keyboard::key::Named};
use std::rc::Rc;

pub(super) const MIN_HEIGHT: f32 = 56.0;
const TARGET: f32 = 48.0;
const DRAG_THRESHOLD: f32 = 4.0;

#[derive(Clone, Copy, Default)]
struct Bounds {
    height: f32,
    max: f32,
    settled: bool,
}

#[derive(Clone, Default)]
pub(super) struct Geometry(Rc<Cell<Bounds>>);

impl Geometry {
    pub(super) fn set(&self, height: f32, max: f32, settled: bool) {
        self.0.set(Bounds {
            height,
            max,
            settled,
        });
    }
}

pub(super) struct Handle<'a, Message> {
    pub geometry: Geometry,
    pub on_height: Box<dyn Fn(f32) -> Message + 'a>,
    pub snaps: Vec<f32>,
    pub dismiss: Option<Message>,
}

#[derive(Default)]
struct HandleState {
    focus: crate::focus::Focus,
    drag: Option<Drag>,
    hovered: bool,
}

struct Drag {
    pointer: Pointer,
    start: f32,
    height: f32,
    moved: bool,
}

impl<Message> Handle<'_, Message> {
    fn cancel(&self, state: &mut HandleState, bounds: Bounds, shell: &mut Shell<'_, Message>) {
        if let Some(drag) = state.drag.take()
            && drag.moved
        {
            shell.publish((self.on_height)(drag.height.min(bounds.max)));
        }
        shell.request_redraw();
    }

    fn next(&self, bounds: Bounds) -> f32 {
        let half = (bounds.max / 2.).max(MIN_HEIGHT).min(bounds.max);
        let first = self.snaps.first().copied().unwrap_or(half).min(bounds.max);
        if let Some(next) = self
            .snaps
            .iter()
            .map(|s| s.min(bounds.max))
            .find(|h| *h > bounds.height)
        {
            next
        } else if first != bounds.height {
            first
        } else if first < bounds.max {
            bounds.max
        } else {
            half
        }
    }
    fn snap(&self, height: f32, max: f32) -> f32 {
        self.snaps
            .iter()
            .map(|s| s.min(max))
            .min_by(|a, b| (a - height).abs().total_cmp(&(b - height).abs()))
            .unwrap_or(height)
    }
}

impl<Message: Clone> Widget<Message, Theme, Renderer> for Handle<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<HandleState>()
    }
    fn state(&self) -> tree::State {
        tree::State::new(HandleState::default())
    }
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, TARGET.into())
    }
    fn layout(&mut self, _: &mut Tree, _: &Renderer, limits: &layout::Limits) -> layout::Node {
        layout::Node::new(limits.resolve(Length::Fill, TARGET, Size::ZERO))
    }
    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        _: &Renderer,
        op: &mut dyn Operation,
    ) {
        let focus = &mut tree.state.downcast_mut::<HandleState>().focus;
        let id = focus.id.clone();
        op.focusable(Some(&id), layout.bounds(), focus);
        op.custom(Some(&id), layout.bounds(), focus);
    }
    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &Renderer,
        _: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<HandleState>();
        let bounds = self.geometry.0.get();
        let over = |p: Point| layout.bounds().contains(p) && viewport.contains(p);
        let hovered = cursor.position().is_some_and(over);
        if state.hovered != hovered {
            state.hovered = hovered;
            shell.request_redraw();
        }
        let activate = |shell: &mut Shell<'_, Message>| {
            let next = self.next(bounds);
            if next != bounds.height {
                shell.publish((self.on_height)(next));
            }
        };
        match event {
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(key @ (Named::Enter | Named::Space)),
                repeat,
                ..
            }) if state.focus.focused => {
                if !repeat && state.focus.key.is_none() && state.drag.is_none() {
                    state.focus.key = Some(*key);
                }
            }
            Event::Keyboard(keyboard::Event::KeyReleased {
                key: keyboard::Key::Named(key),
                ..
            }) if state.focus.key == Some(*key) => {
                state.focus.key = None;
                if state.focus.focused {
                    activate(shell);
                }
            }
            Event::Window(window::Event::Unfocused) => {
                state.focus.key = None;
                state.hovered = false;
                self.cancel(state, bounds, shell);
                return;
            }
            _ => match pointer_event(event, cursor) {
                Some(Phase::Down(pointer, p))
                    if over(p) && bounds.settled && state.drag.is_none() =>
                {
                    state.focus.focused = true;
                    state.focus.visible = false;
                    state.focus.key = None;
                    state.drag = Some(Drag {
                        pointer,
                        start: p.y,
                        height: bounds.height,
                        moved: false,
                    });
                }
                Some(Phase::Lost(pointer))
                    if state.drag.as_ref().is_some_and(|d| d.pointer == pointer) =>
                {
                    self.cancel(state, bounds, shell);
                    return;
                }
                Some(phase @ (Phase::Move(pointer, p) | Phase::Up(pointer, p))) => {
                    let Some(drag) = state.drag.as_mut().filter(|d| d.pointer == pointer) else {
                        return;
                    };
                    let end = matches!(phase, Phase::Up(..));
                    let delta = drag.start - p.y;
                    drag.moved |= delta.abs() >= DRAG_THRESHOLD;
                    if drag.moved {
                        let height = (drag.height + delta).max(MIN_HEIGHT).min(bounds.max);
                        if end
                            && height < 80.0
                            && delta < 0.0
                            && let Some(dismiss) = &self.dismiss
                        {
                            shell.publish(dismiss.clone());
                        } else {
                            shell.publish((self.on_height)(if end {
                                self.snap(height, bounds.max)
                            } else {
                                height
                            }));
                        }
                    } else if end && over(p) {
                        activate(shell);
                    }
                    if end {
                        state.drag = None;
                    }
                }
                _ => return,
            },
        }
        shell.capture_event();
        shell.request_redraw();
    }
    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        use iced::advanced::Renderer as _;
        let state = tree.state.downcast_ref::<HandleState>();
        let b = layout.bounds();
        let Some(clip) = b.intersection(viewport) else {
            return;
        };
        let focused = state.focus.visible && state.focus.focused;
        let pressed = state.drag.is_some() || state.focus.key.is_some();
        renderer.with_layer(clip, |r| {
            if focused || state.hovered || pressed {
                let opacity = if pressed {
                    tokens::state::PRESSED
                } else if focused {
                    tokens::state::FOCUS
                } else {
                    tokens::state::HOVER
                };
                r.fill_quad(
                    renderer::Quad {
                        bounds: Rectangle::new(
                            Point::new(b.center_x() - 32., b.y + 4.),
                            Size::new(64., 28.),
                        ),
                        border: Border {
                            radius: 14.0.into(),
                            color: theme.colors.primary,
                            width: if focused { 2. } else { 0. },
                        },
                        ..Default::default()
                    },
                    crate::theme::alpha(theme.colors.on_surface, opacity),
                );
            }
            r.fill_quad(
                renderer::Quad {
                    bounds: Rectangle::new(
                        Point::new(b.center_x() - 16., b.y + 16.),
                        Size::new(32., 4.),
                    ),
                    border: Border {
                        radius: 2.0.into(),
                        ..Default::default()
                    },
                    ..Default::default()
                },
                theme.colors.on_surface_variant,
            );
        });
    }
    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        _: &Renderer,
    ) -> mouse::Interaction {
        if tree.state.downcast_ref::<HandleState>().drag.is_some() {
            mouse::Interaction::Grabbing
        } else if cursor.is_over(layout.bounds()) && cursor.is_over(*viewport) {
            mouse::Interaction::Grab
        } else {
            mouse::Interaction::None
        }
    }
}
