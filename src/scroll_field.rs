//! A controlled wheel of discrete values with native keyboard entry.
//! See the [time picker examples](crate::guide::components::time_picker).
mod editor;
use crate::{
    Element, Theme, TypeScale, TypeStyle, Typography,
    focus::Focus,
    motion::Transition,
    pointer::{Phase, Pointer, gesture},
    theme::{alpha, mix},
    tokens,
};
use iced::advanced::{
    Clipboard, Layout, Shell, Widget, layout, renderer, text,
    widget::{Operation, Tree, tree},
};
use iced::{
    Border, Color, Event, Length, Point, Rectangle, Renderer, Size,
    keyboard::{self, key::Named},
    mouse, window,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use unicode_segmentation::UnicodeSegmentation;

/// Minimum width of the visual field at the default type scale.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum ScrollFieldSize {
    /// One or two digits.
    #[default]
    Small,
    /// Three digits.
    Medium,
    /// Four digits.
    Large,
}
impl ScrollFieldSize {
    pub const fn min_width(self) -> f32 {
        match self {
            Self::Small => 100.,
            Self::Medium => 144.,
            Self::Large => 186.,
        }
    }
}

/// Scroll or drag, tap a neighbor, or press Up or Down to choose a value.
/// Click the center, type, or press Enter or Space to edit the value directly.
/// Enter accepts a match. Escape and focus loss discard the local text draft.
pub struct ScrollField<'a, Value, Message> {
    options: Vec<Value>,
    selected: Value,
    format: Box<dyn Fn(&Value) -> String + 'a>,
    change: Option<Box<dyn Fn(Value) -> Message + 'a>>,
    disabled: bool,
    looping: bool,
    size: ScrollFieldSize,
    width: Length,
    height: Length,
    typography: Typography,
}

/// Supply an ordered list of distinct values and the current selection.
/// An empty list, missing selection or missing callback makes the field inert.
/// Use [`crate::scroll_time_picker`] for hours and minutes.
pub fn scroll_field<'a, Value: ToString + 'a, Message>(
    options: impl IntoIterator<Item = Value>,
    selected: Value,
) -> ScrollField<'a, Value, Message> {
    ScrollField {
        options: options.into_iter().collect(),
        selected,
        format: Box::new(ToString::to_string),
        change: None,
        disabled: false,
        looping: false,
        size: ScrollFieldSize::Small,
        width: Length::Shrink,
        height: Length::Shrink,
        typography: Typography::default(),
    }
}
impl<'a, Value, Message> ScrollField<'a, Value, Message> {
    /// Called only when the proposed value differs from the supplied selection.
    pub fn on_change(mut self, change: impl Fn(Value) -> Message + 'a) -> Self {
        self.change = Some(Box::new(change));
        self
    }
    /// Give each option a distinct display and input label, e.g. `|v| format!("{v:02}")`.
    pub fn format(mut self, format: impl Fn(&Value) -> String + 'a) -> Self {
        self.format = Box::new(format);
        self
    }
    /// Allow scrolling across either endpoint. Defaults to a finite list.
    pub fn looping(mut self, looping: bool) -> Self {
        self.looping = looping;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn size(mut self, size: ScrollFieldSize) -> Self {
        self.size = size;
        self
    }
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }
    /// Height of the complete interaction area, including space for the
    /// partially visible neighbors. The default reserves at least 144px.
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }
    pub(crate) fn with_typography(mut self, typography: Typography) -> Self {
        self.typography = typography;
        self
    }
}
impl<'a, Value: PartialEq + Clone + 'a, Message: 'a> From<ScrollField<'a, Value, Message>>
    for Element<'a, Message>
{
    fn from(field: ScrollField<'a, Value, Message>) -> Self {
        crate::fonts::ensure_loaded();
        let index = field.options.iter().position(|v| v == &field.selected);
        let labels: Rc<[String]> = field.options.iter().map(field.format).collect();
        let values = field.options;
        let change = field
            .change
            .filter(|_| index.is_some() && !field.disabled)
            .map(|f| {
                Box::new(move |i: usize| f(values[i].clone())) as Box<dyn Fn(usize) -> Message>
            });
        let active = field.typography.emphasized(TypeScale::DisplayLarge);
        let looping = field.looping && labels.len() > 1;
        Element::new(Wheel {
            labels,
            index: index.unwrap_or(0),
            looping,
            change,
            width: field.width,
            height: field.height,
            active,
            error: field.typography.style(TypeScale::BodySmall),
            size: field.size,
        })
    }
}

struct Wheel<'a, Message> {
    labels: Rc<[String]>,
    index: usize,
    looping: bool,
    change: Option<Box<dyn Fn(usize) -> Message + 'a>>,
    width: Length,
    height: Length,
    active: TypeStyle,
    error: TypeStyle,
    size: ScrollFieldSize,
}
#[derive(Clone, Copy)]
struct Drag {
    pointer: Pointer,
    start: Point,
    origin: f32,
    moved: bool,
}
type Paragraph = text::paragraph::Plain<<Renderer as text::Renderer>::Paragraph>;
struct State {
    // Keep only visible paragraphs, including the two partial rows during a drag.
    rows: RefCell<[Paragraph; 5]>,
    measurement: Option<(TypeStyle, f32)>,
    enabled: bool,
    labels: Rc<[String]>,
    index: usize,
    looping: bool,
    focus: Focus,
    drag: Option<Drag>,
    editor: Option<Box<editor::Editor>>,
    // Fractional rows measured from the application-owned selection.
    offset: Transition,
    motion: Cell<tokens::Motion>,
    remainder: f32,
    direction: i32,
    hovered: bool,
}
impl State {
    fn snap(&mut self, now: iced::time::Instant) -> bool {
        let motion = self.motion.get();
        self.offset.set_motion(
            0.,
            now,
            motion.short,
            motion.spatial(crate::MotionSpeed::Fast),
        ) | self.offset.tick(now)
    }
}
impl<Message> Wheel<'_, Message> {
    fn initial(&self) -> State {
        State {
            rows: RefCell::default(),
            measurement: None,
            enabled: self.change.is_some(),
            labels: self.labels.clone(),
            index: self.index,
            looping: self.looping,
            focus: Focus::default(),
            drag: None,
            editor: None,
            offset: Transition::standard(0.),
            motion: Cell::new(tokens::Motion::default()),
            remainder: 0.,
            direction: 0,
            hovered: false,
        }
    }
    fn option(&self, delta: i32) -> Option<usize> {
        let n = self.labels.len() as i64;
        let at = self.index as i64 + i64::from(delta);
        if self.looping {
            Some(at.rem_euclid(n) as usize)
        } else {
            (0..n).contains(&at).then_some(at as usize)
        }
    }
    fn choose(&self, state: &mut State, delta: i32, shell: &mut Shell<'_, Message>) {
        let delta = if self.looping {
            delta
        } else {
            delta.clamp(
                -(self.index as i32),
                self.labels.len() as i32 - 1 - self.index as i32,
            )
        };
        if let Some(i) = self.option(delta)
            && i != self.index
            && let Some(change) = &self.change
        {
            state.direction = delta.signum();
            shell.publish(change(i));
        }
    }
    fn natural_size(&self, state: &mut State) -> Size {
        let widest = match state.measurement {
            Some((style, width)) if style == self.active => width,
            _ => {
                // Measure each distinct label once per list or type change.
                let mut probe = Paragraph::default();
                let width = self
                    .labels
                    .iter()
                    .map(|label| {
                        probe.update(text_run(label, self.active));
                        probe.min_width()
                    })
                    .fold(0., f32::max);
                state.measurement = Some((self.active, width));
                width
            }
        };
        let padding = if self.size == ScrollFieldSize::Large {
            48.
        } else {
            32.
        };
        Size::new(
            self.size.min_width().max(widest + padding),
            (self.active.line_height + 80.).max(144.),
        )
    }
    fn style(&self, state: &State, width: f32) -> TypeStyle {
        let span = state.measurement.map_or(0., |(_, w)| w);
        let scale = ((width - 12.) / span.max(1.)).clamp(0.1, 1.);
        TypeStyle {
            size: self.active.size * scale,
            line_height: self.active.line_height * scale,
            ..self.active
        }
    }
    fn drag_offset(&self, distance: f32) -> f32 {
        if self.looping {
            distance
        } else {
            distance.clamp(
                -(self.index as f32),
                (self.labels.len() - 1 - self.index) as f32,
            )
        }
    }
}

// Reserve 48px above and below the center. Only the ink is cropped.
fn surface(target: Rectangle) -> Rectangle {
    let inset = (target.height / 12.).min(12.);
    Rectangle {
        y: target.y + inset,
        height: target.height - 2. * inset,
        ..target
    }
}
fn stride(target: Rectangle) -> f32 {
    (surface(target).height * 0.45).max(1.)
}
fn region(target: Rectangle, p: Point) -> i32 {
    let middle = (target.height / 6.).max(24.).min(target.height / 2.);
    if p.y < target.center_y() - middle {
        -1
    } else if p.y >= target.center_y() + middle {
        1
    } else {
        0
    }
}
fn row(target: Rectangle, distance: f32) -> Rectangle {
    let h = stride(target);
    Rectangle {
        y: target.center_y() + (distance - 0.5) * h,
        height: h,
        ..target
    }
}
impl<Message> Widget<Message, Theme, Renderer> for Wheel<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }
    fn state(&self) -> tree::State {
        tree::State::new(self.initial())
    }
    fn diff(&self, t: &mut Tree) {
        let s = t.state.downcast_mut::<State>();
        if self.change.is_some() != s.enabled
            || self.labels != s.labels
            || s.looping != self.looping
        {
            let mut replacement = self.initial();
            if self.change.is_some() {
                replacement.focus = std::mem::take(&mut s.focus);
            }
            *s = replacement;
        } else if !s.enabled {
            s.index = self.index;
        } else if s.index != self.index {
            let mut delta = self.index as i32 - s.index as i32;
            let count = self.labels.len() as i32;
            if self.looping
                && (delta.abs() * 2 > count
                    || (delta.abs() * 2 == count && s.direction * delta < 0))
            {
                delta -= count * delta.signum();
            }
            // Retain the current on-screen position across rebuild and reversal,
            // including a swipe that crossed the loop seam more than once.
            let mut offset = s.offset.value - delta as f32;
            if self.looping && offset.abs() > count as f32 / 2. {
                offset -= (offset / count as f32).round() * count as f32;
            }
            s.offset = Transition::standard(offset.clamp(-2., 2.));
            s.index = self.index;
            s.drag = None;
            s.editor = None;
            s.direction = 0;
        }
    }
    fn size(&self) -> Size<Length> {
        Size::new(self.width, self.height)
    }
    fn layout(&mut self, t: &mut Tree, r: &Renderer, limits: &layout::Limits) -> layout::Node {
        let state = t.state.downcast_mut::<State>();
        let error = if state.editor.as_ref().is_some_and(|e| e.invalid) {
            self.error.line_height + 4.
        } else {
            0.
        };
        let target = limits.shrink(Size::new(0., error)).resolve(
            self.width,
            self.height,
            self.natural_size(state),
        );
        let mut children = vec![layout::Node::new(target)];
        let style = self.style(state, target.width);
        if let Some(editor) = state.editor.as_mut() {
            children.push(editor.layout(r, surface(Rectangle::new(Point::ORIGIN, target)), style));
        }
        layout::Node::with_children(
            Size::new(
                target.width,
                (target.height + error).min(limits.max().height),
            ),
            children,
        )
    }
    fn operate(&mut self, t: &mut Tree, l: Layout<'_>, r: &Renderer, op: &mut dyn Operation) {
        let s = t.state.downcast_mut::<State>();
        let target = l.child(0).bounds();
        if let Some(editor) = &mut s.editor {
            if let Some(input) = l.children().nth(1) {
                editor.operate(input, r, op);
                s.focus.focused = editor.focused();
            }
            if editor.invalid {
                op.text(
                    None,
                    Rectangle {
                        y: target.y + target.height,
                        height: self.error.line_height,
                        ..target
                    },
                    "Invalid value",
                );
            }
            return;
        }
        if self.change.is_some() {
            op.focusable(Some(&s.focus.id.clone()), target, &mut s.focus);
        }
        for delta in [0, -1, 1] {
            if let Some(i) = self.option(delta) {
                op.text(None, row(target, delta as f32), &self.labels[i]);
            }
        }
    }
    fn update(
        &mut self,
        t: &mut Tree,
        event: &Event,
        l: Layout<'_>,
        cursor: mouse::Cursor,
        r: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if self.change.is_none() {
            return;
        }
        let s = t.state.downcast_mut::<State>();
        let target = l.child(0).bounds();
        let over = cursor.is_over(target) && cursor.is_over(*viewport);
        if let Some(editor) = &mut s.editor {
            let Some(input) = l.children().nth(1) else {
                return;
            };
            let result = editor.update(
                event,
                input,
                cursor,
                r,
                clipboard,
                shell,
                viewport,
                &self.labels,
            );
            match result {
                editor::Result::Continue => return,
                editor::Result::Commit(i) => self.choose(s, i as i32 - self.index as i32, shell),
                editor::Result::Cancel | editor::Result::Blur => {}
            }
            // A click can clear the scope and refocus the native input in
            // one event. Enter and Escape return focus to the wheel.
            s.focus.focused = !matches!(result, editor::Result::Blur);
            s.editor = None;
            shell.invalidate_layout();
            shell.request_redraw();
            return;
        }
        if s.hovered != over {
            s.hovered = over;
            shell.request_redraw();
        }
        let now = match event {
            Event::Window(window::Event::RedrawRequested(now)) => *now,
            _ => crate::motion::now(),
        };
        let mut edit = None;
        let mut handled = false;
        if let Some((pointer, phase)) = gesture(event, cursor) {
            match phase {
                Phase::Start(p)
                    if s.drag.is_none() && target.contains(p) && viewport.contains(p) =>
                {
                    s.drag = Some(Drag {
                        pointer,
                        start: p,
                        origin: s.offset.value,
                        moved: false,
                    });
                    s.focus.focused = true;
                    s.focus.visible = false;
                    s.remainder = 0.;
                    handled = true;
                }
                Phase::Move(p) | Phase::End(p)
                    if s.drag.is_some_and(|drag| drag.pointer == pointer) =>
                {
                    let drag = s.drag.as_mut().unwrap();
                    let dy = drag.start.y - p.y;
                    drag.moved |= dy.abs() > 4.;
                    if drag.moved {
                        s.offset = Transition::standard(
                            self.drag_offset(drag.origin + dy / stride(target)),
                        );
                    }
                    if matches!(phase, Phase::End(_)) {
                        let drag = s.drag.take().unwrap();
                        if drag.moved {
                            self.choose(s, s.offset.value.round() as i32, shell);
                        } else if target.contains(p)
                            && viewport.contains(p)
                            && region(target, p) == region(target, drag.start)
                        {
                            let delta = region(target, p);
                            if delta == 0 {
                                edit = Some(None);
                            } else {
                                self.choose(s, delta, shell);
                            }
                        }
                    }
                    handled = true;
                }
                Phase::Lost => {
                    if s.drag.is_some_and(|drag| drag.pointer == pointer) {
                        s.drag = None;
                        shell.request_redraw();
                    }
                    s.remainder = 0.;
                }
                _ => {}
            }
        } else {
            match event {
                Event::Mouse(mouse::Event::WheelScrolled { delta }) if over && s.drag.is_none() => {
                    let lines = match delta {
                        mouse::ScrollDelta::Lines { y, .. } => -*y,
                        mouse::ScrollDelta::Pixels { y, .. } => -*y / stride(target),
                    };
                    if lines.is_finite()
                        && lines != 0.
                        && self.labels.len() > 1
                        && self.option(lines.signum() as i32).is_some()
                    {
                        if s.remainder * lines < 0. {
                            s.remainder = 0.;
                        }
                        s.remainder += lines;
                        let rows = s.remainder.trunc();
                        s.remainder -= rows;
                        self.choose(s, rows as i32, shell);
                        handled = true;
                    }
                }
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key,
                    modifiers,
                    text,
                    ..
                }) if s.focus.focused
                    && s.drag.is_none()
                    && !modifiers.command()
                    && !modifiers.alt() =>
                {
                    let delta = match key {
                        keyboard::Key::Named(Named::ArrowUp) => Some(-1),
                        keyboard::Key::Named(Named::ArrowDown) => Some(1),
                        keyboard::Key::Named(Named::Home) => Some(-(self.index as i32)),
                        keyboard::Key::Named(Named::End) => {
                            Some((self.labels.len() - 1 - self.index) as i32)
                        }
                        keyboard::Key::Named(Named::Enter | Named::Space) => {
                            edit = Some(None);
                            None
                        }
                        keyboard::Key::Character(_) if text.is_some() => {
                            edit = Some(text.as_ref().map(ToString::to_string));
                            None
                        }
                        _ => None,
                    };
                    if let Some(delta) = delta {
                        self.choose(s, delta, shell);
                    }
                    handled = delta.is_some() || edit.is_some();
                    if handled {
                        s.focus.visible = true;
                        s.remainder = 0.;
                    }
                }
                Event::Window(window::Event::Unfocused) => {
                    s.drag = None;
                    s.remainder = 0.;
                }
                _ => {}
            }
        }
        if let Some(initial) = edit {
            s.editor = Some(Box::new(editor::Editor::new(
                &self.labels,
                self.index,
                initial,
            )));
            s.offset = Transition::standard(0.);
            shell.invalidate_layout();
        }
        if handled {
            shell.capture_event();
            shell.request_redraw();
        }
        if s.drag.is_none() && s.snap(now) {
            shell.request_redraw();
        }
    }
    fn mouse_interaction(
        &self,
        t: &Tree,
        l: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        _: &Renderer,
    ) -> mouse::Interaction {
        let s = t.state.downcast_ref::<State>();
        if s.drag.is_some() {
            mouse::Interaction::Grabbing
        } else if self.change.is_some()
            && cursor.is_over(l.child(0).bounds())
            && cursor.is_over(*viewport)
        {
            if s.editor.is_some() {
                mouse::Interaction::Text
            } else {
                mouse::Interaction::Pointer
            }
        } else {
            mouse::Interaction::None
        }
    }
    fn draw(
        &self,
        t: &Tree,
        r: &mut Renderer,
        theme: &Theme,
        _: &renderer::Style,
        l: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        use iced::advanced::Renderer as _;
        let state = t.state.downcast_ref::<State>();
        state.motion.set(theme.effective_motion());
        let target = l.child(0).bounds();
        let area = surface(target);
        let Some(clip) = area.intersection(viewport) else {
            return;
        };
        let c = theme.colors;
        let disabled = self.change.is_none();
        let radius = theme.shapes.radius(crate::ShapeScale::Large).max(16.);
        let field_color = c.surface_container_lowest;
        if state.editor.is_none()
            && state.focus.visible
            && state.focus.focused
            && !state.focus.suppressed
        {
            r.fill_quad(
                renderer::Quad {
                    bounds: area.expand(4.),
                    border: Border {
                        radius: (radius + 4.).into(),
                        width: 2.,
                        color: c.secondary,
                    },
                    ..Default::default()
                },
                Color::TRANSPARENT,
            );
        }
        if let Some(editor) = &state.editor {
            if let Some(input) = l.children().nth(1) {
                editor.draw(r, theme, input, cursor, viewport);
            }
            if editor.invalid {
                let bounds = Rectangle {
                    y: target.y + target.height,
                    height: self.error.line_height,
                    ..target
                };
                draw_text(
                    r,
                    &mut state.rows.borrow_mut()[0],
                    "Invalid value",
                    bounds,
                    self.error,
                    c.error,
                    *viewport,
                );
            }
            return;
        }
        let layer = if disabled {
            0.
        } else if state.drag.is_some() {
            tokens::state::PRESSED
        } else if state.hovered {
            tokens::state::HOVER
        } else {
            0.
        };
        let background = if disabled {
            alpha(field_color, 0.38)
        } else {
            mix(field_color, c.on_surface, layer)
        };
        r.fill_quad(
            renderer::Quad {
                bounds: area,
                border: Border {
                    radius: radius.into(),
                    ..Default::default()
                },
                ..Default::default()
            },
            background,
        );
        let offset = state.offset.value;
        let center = offset.round() as i32;
        let style = self.style(state, area.width);
        let mut rows = state.rows.borrow_mut();
        r.with_layer(clip, |r| {
            for (paragraph, delta) in rows
                .iter_mut()
                .zip(center.saturating_sub(2)..=center.saturating_add(2))
            {
                let Some(i) = self.option(delta) else {
                    continue;
                };
                let distance = delta as f32 - offset;
                let bounds = row(target, distance);
                if !bounds.intersects(&clip) {
                    continue;
                }
                let amount = distance.abs().min(1.);
                let mut color = mix(c.on_surface, c.outline, amount);
                if disabled {
                    color = alpha(color, 0.38);
                }
                let scale = 1. - amount * 0.25;
                draw_text(
                    r,
                    paragraph,
                    &self.labels[i],
                    bounds,
                    TypeStyle {
                        size: style.size * scale,
                        line_height: style.line_height * scale,
                        ..style
                    },
                    color,
                    clip,
                );
            }
        });
    }
}
fn text_run(label: &str, style: TypeStyle) -> text::Text<&str> {
    text::Text {
        content: label,
        bounds: Size::INFINITE,
        size: style.size.into(),
        line_height: text::LineHeight::Absolute(style.line_height.into()),
        font: style.font,
        align_x: text::Alignment::Left,
        align_y: iced::alignment::Vertical::Top,
        shaping: text::Shaping::Advanced,
        wrapping: text::Wrapping::None,
    }
}
fn draw_text(
    r: &mut Renderer,
    paragraph: &mut Paragraph,
    label: &str,
    bounds: Rectangle,
    style: TypeStyle,
    color: Color,
    clip: Rectangle,
) {
    use text::Renderer as _;
    // TinySkia uses measured paragraph bounds to clip partial glyphs.
    paragraph.update(text_run(label, style));
    let origin = Point::new(
        bounds.center_x() - paragraph.min_width() / 2.,
        bounds.center_y() - paragraph.min_height() / 2.,
    );
    r.fill_paragraph(paragraph.raw(), origin, color, clip);
}
