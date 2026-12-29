//! Common gesture ownership, keyboard movement and finite handle transitions.
use super::*;
use iced::{
    keyboard::{self, key::Named},
    touch,
};

pub(super) struct Drag<const N: usize> {
    finger: Option<touch::Finger>,
    index: Option<usize>,
    last: [f32; N],
}

impl<const N: usize> State<N> {
    fn focus_index(&self) -> Option<usize> {
        self.handles.iter().position(|h| h.focus.focused)
    }
    fn select(&mut self, index: Option<usize>) {
        for (i, handle) in self.handles.iter_mut().enumerate() {
            handle.focus.focused = index == Some(i);
            handle.focus.visible = false;
            handle.focus.key = None;
        }
        self.space = None;
    }

    fn feedback(
        &mut self,
        event: &Event,
        hovered: Option<usize>,
        expressive: bool,
        labeled: bool,
    ) -> bool {
        let now = match event {
            Event::Window(window::Event::RedrawRequested(now)) => *now,
            _ => crate::motion::now(),
        };
        let motion = self.motion.get();
        let focus = self.focus_index();
        let pressed = self
            .drag
            .as_ref()
            .map(|d| d.index.unwrap_or(self.last_active));
        let selected = pressed.or_else(|| focus.filter(|&i| self.handles[i].focus.visible));
        if expressive && let Some(i) = selected {
            self.last_active = i;
        }
        let mut redraw = false;
        for (i, h) in self.handles.iter_mut().enumerate() {
            let target = if !expressive && hovered == Some(i) {
                tokens::state::HOVER
            } else {
                0.
            };
            let (held, show) = if expressive {
                (selected == Some(i), selected == Some(i))
            } else {
                (
                    pressed == Some(i),
                    hovered == Some(i) || pressed.is_some() || focus.is_some(),
                )
            };
            redraw |= h.hover.set_motion(
                target,
                now,
                motion.short,
                motion.effects(crate::MotionSpeed::Fast),
            );
            redraw |= h.press.set_motion(
                f32::from(held),
                now,
                motion.short,
                motion.spatial(crate::MotionSpeed::Fast),
            );
            redraw |= h.label.set_motion(
                f32::from(labeled && show),
                now,
                motion.slider_label,
                motion.spatial(crate::MotionSpeed::Fast),
            );
            redraw |= h.hover.tick(now) | h.press.tick(now) | h.label.tick(now);
        }
        redraw
    }
}

impl<'a, Message: Clone + 'a, const N: usize> Control<'a, Message, N> {
    fn change(&self, mut values: [f32; N], index: usize, value: f32) -> [f32; N] {
        values[index] = if N == 1 {
            value
        } else if index == 0 {
            value.min(values[1])
        } else {
            value.max(values[0])
        };
        values
    }

    fn keyboard(
        &self,
        state: &mut State<N>,
        event: &keyboard::Event,
        shell: &mut Shell<'_, Message>,
    ) {
        let Some(index) = state.focus_index() else {
            state.space = None;
            return;
        };
        if state.drag.is_some() {
            return;
        }
        let focus = &mut state.handles[index].focus;
        match event {
            keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(Named::Space),
                repeat,
                ..
            } => {
                if !repeat {
                    state.space = Some(index);
                }
            }
            keyboard::Event::KeyReleased {
                key: keyboard::Key::Named(Named::Space),
                ..
            } => {
                state.space = None;
            }
            keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(key),
                ..
            } => {
                let movement = match (*key, state.space == Some(index)) {
                    (Named::ArrowDown | Named::ArrowLeft, true) => Named::PageDown,
                    (Named::ArrowUp | Named::ArrowRight, true) => Named::PageUp,
                    _ => *key,
                };
                let values = self.values();
                let Some(next) = self.scale.keyboard_value(values[index], movement) else {
                    return;
                };
                let changed = self.change(values, index, next);
                if changed != values {
                    shell.publish(self.on_change.as_ref().unwrap()(changed));
                }
                focus.key = Some(*key);
                focus.visible = true;
                state.last_active = index;
            }
            keyboard::Event::KeyReleased {
                key: keyboard::Key::Named(key),
                ..
            } if focus.key == Some(*key) => {
                focus.key = None;
                if let Some(message) = &self.on_release {
                    shell.publish(message.clone());
                }
            }
            _ => return,
        }
        shell.capture_event();
        shell.request_redraw();
    }

    pub(super) fn update(
        &self,
        tree: &mut Tree,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if !self.enabled() {
            return;
        }
        let state = tree.state.downcast_mut::<State<N>>();
        if state.focus_index() != state.space {
            state.space = None;
        }
        let axis = self.axis(bounds);
        let over = axis.span > 0. && cursor.is_over(axis.target) && cursor.is_over(*viewport);
        // The iced cursor includes a scroll parent's translation, unlike the
        // raw event position. Track the finger separately through release.
        let point = cursor.position().map(|p| axis.coordinate(p));
        let positions = self.positions(axis);
        let nearest = point.map(|x| usize::from(N == 2 && x >= (positions[0] + positions[1]) / 2.));
        let mut cancelled = false;
        let mut change = false;
        let mut release = false;
        let finger = match event {
            Event::Touch(
                touch::Event::FingerPressed { id, .. }
                | touch::Event::FingerMoved { id, .. }
                | touch::Event::FingerLifted { id, .. }
                | touch::Event::FingerLost { id, .. },
            ) => Some(*id),
            _ => None,
        };
        let owns = state.drag.as_ref().is_some_and(|d| d.finger == finger);
        match event {
            Event::Keyboard(key) => self.keyboard(state, key, shell),
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. })
                if over && state.drag.is_none() =>
            {
                // Wait for direction when directly pressing coincident handles.
                let index = if N == 2
                    && positions[0] == positions[1]
                    && point.is_some_and(|p| (p - positions[0]).abs() < 1.)
                {
                    None
                } else {
                    nearest
                };
                state.select(index);
                state.drag = Some(Drag {
                    finger,
                    index,
                    last: self.values(),
                });
                change = true;
            }
            Event::Mouse(mouse::Event::CursorMoved { .. })
            | Event::Touch(touch::Event::FingerMoved { .. })
                if owns =>
            {
                change = true
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. })
                if owns =>
            {
                change = true;
                release = true;
            }
            Event::Window(window::Event::Unfocused) => {
                for handle in &mut state.handles {
                    handle.focus.key = None;
                }
                state.space = None;
                cancelled = true;
            }
            Event::Mouse(mouse::Event::CursorLeft) if state.drag.is_none() || owns => {
                cancelled = true
            }
            Event::Touch(touch::Event::FingerLost { .. }) if owns => cancelled = true,
            _ => {}
        }
        if cancelled {
            state.drag = None;
            shell.request_redraw();
        }
        if change {
            let mut drag = state.drag.take().unwrap();
            if axis.span > 0.
                && let Some(at) = point
            {
                let value = self.scale.value_at((at - axis.start) / axis.span);
                let values = self.values();
                if drag.index.is_none() && value != values[0] {
                    drag.index = Some(usize::from(value > values[0]));
                    state.select(drag.index);
                }
                if let Some(index) = drag.index {
                    state.last_active = index;
                    let changed = self.change(values, index, value);
                    if drag.last != changed {
                        shell.publish(self.on_change.as_ref().unwrap()(changed));
                        drag.last = changed;
                    }
                }
            }
            if release {
                if let Some(message) = &self.on_release {
                    shell.publish(message.clone());
                }
            } else {
                state.drag = Some(drag);
            }
            shell.capture_event();
            shell.request_redraw();
        }
        let hovered = nearest.filter(|_| over && !cancelled);
        if state.feedback(event, hovered, self.expressive(), self.labeled) {
            shell.request_redraw();
        }
    }

    pub(super) fn mouse_interaction(
        &self,
        tree: &Tree,
        bounds: Rectangle,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) -> mouse::Interaction {
        let axis = self.axis(bounds);
        if self.enabled()
            && (tree.state.downcast_ref::<State<N>>().drag.is_some()
                || (axis.span > 0. && cursor.is_over(axis.target) && cursor.is_over(*viewport)))
        {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::None
        }
    }
}
