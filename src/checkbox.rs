//! Material checkbox with a circular state layer and finite selection motion.
use crate::{
    Element, Theme, fonts,
    motion::Transition,
    pointer::{Phase, Pointer, gesture},
    theme::alpha,
    tokens,
};
use iced::advanced::{
    Clipboard, Layout, Shell, Widget, layout, renderer,
    svg::{Handle, Renderer as _, Svg},
    widget::{Operation, Tree, tree},
};
use iced::widget::{self, text};
use iced::{
    Border, Color, Event, Font, Length, Pixels, Point, Rectangle, Renderer, Size, mouse, window,
};
use std::cell::{Cell, RefCell};

use crate::ripple::PressRipple;

/// A controlled checkbox. Omitting `on_toggle` makes it disabled.
/// The label and 48px target both activate on a matching pointer press/release.
/// See the [rendered examples](crate::guide::components::checkbox) for appearance variants and interaction.
pub struct Checkbox<'a, Message> {
    checked: bool,
    radio: bool,
    switch: bool,
    switch_icons: bool,
    indeterminate: bool,
    error: bool,
    label: Option<text::Fragment<'a>>,
    on_toggle: Option<Box<dyn Fn(bool) -> Message + 'a>>,
    disabled: bool,
    width: Length,
    size: f32,
    spacing: f32,
    font: Font,
    text_size: Pixels,
    line_height: text::LineHeight,
    shaping: text::Shaping,
    wrapping: text::Wrapping,
}

#[cfg_attr(iced_m3_doc_media, doc = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/generated/checkbox-primary.md")))]
pub fn checkbox<'a, Message>(checked: bool) -> Checkbox<'a, Message> {
    fonts::ensure_loaded();
    Checkbox {
        checked,
        radio: false,
        switch: false,
        switch_icons: false,
        indeterminate: false,
        error: false,
        label: None,
        on_toggle: None,
        disabled: false,
        width: Length::Shrink,
        size: tokens::size::CHECKBOX,
        spacing: tokens::spacing::XS,
        font: fonts::REGULAR,
        text_size: 16.0.into(),
        line_height: text::LineHeight::Absolute(24.0.into()),
        shaping: text::Shaping::Advanced,
        wrapping: text::Wrapping::WordOrGlyph,
    }
}

impl<'a, Message> Checkbox<'a, Message> {
    pub(crate) fn with_typography(mut self, typography: crate::Typography) -> Self {
        let style = typography.style(crate::TypeScale::BodyLarge);
        self.font = style.font;
        self.text_size = style.size.into();
        self.line_height = text::LineHeight::Absolute(style.line_height.into());
        self
    }
    fn enabled(&self) -> bool {
        !self.disabled && self.on_toggle.is_some()
    }
    pub(crate) fn switch_icons(mut self, icons: bool) -> Self {
        self.switch_icons = icons;
        self
    }
    pub(crate) fn into_switch(mut self) -> Self {
        self.switch = true;
        self.size = tokens::size::SWITCH_WIDTH;
        self.spacing = 8.0;
        self
    }
    pub(crate) fn into_radio(mut self) -> Self {
        self.radio = true;
        self.size = tokens::size::RADIO;
        self
    }
    pub fn label(mut self, label: impl text::IntoFragment<'a>) -> Self {
        self.label = Some(label.into_fragment());
        self
    }
    pub fn on_toggle(mut self, handler: impl Fn(bool) -> Message + 'a) -> Self {
        self.on_toggle = Some(Box::new(handler));
        self
    }
    pub fn on_toggle_maybe(mut self, handler: Option<impl Fn(bool) -> Message + 'a>) -> Self {
        self.on_toggle = handler.map(|f| Box::new(f) as _);
        self
    }
    /// Disable interaction without discarding the handler (default: false).
    /// Builder order does not affect this override. Clearing it still requires
    /// a handler before the control can respond.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// Display a mixed selection. The application still owns the Boolean value.
    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }
    pub fn error(mut self, error: bool) -> Self {
        self.error = error;
        self
    }
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }
    /// Change the visible box size, keeping at least the standard target size.
    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        self.size = size.into().0.max(1.0);
        self
    }
    /// Gap between the padded target and its label.
    pub fn spacing(mut self, spacing: impl Into<Pixels>) -> Self {
        self.spacing = spacing.into().0.max(0.0);
        self
    }
    pub fn font(mut self, font: Font) -> Self {
        self.font = font;
        self
    }
    pub fn text_size(mut self, size: impl Into<Pixels>) -> Self {
        self.text_size = size.into();
        self
    }
    pub fn text_line_height(mut self, height: impl Into<text::LineHeight>) -> Self {
        self.line_height = height.into();
        self
    }
    pub fn text_shaping(mut self, shaping: text::Shaping) -> Self {
        self.shaping = shaping;
        self
    }
    pub fn text_wrapping(mut self, wrapping: text::Wrapping) -> Self {
        self.wrapping = wrapping;
        self
    }
}

impl<'a, Message: 'a> From<Checkbox<'a, Message>> for Element<'a, Message> {
    fn from(checkbox: Checkbox<'a, Message>) -> Self {
        let enabled = checkbox.enabled();
        let has_label = checkbox.label.is_some();
        let label = widget::text(checkbox.label.unwrap_or_else(|| "".into()))
            .font(checkbox.font)
            .size(checkbox.text_size)
            .line_height(checkbox.line_height)
            .shaping(checkbox.shaping)
            .wrapping(checkbox.wrapping)
            .style(move |theme: &Theme| text::Style {
                color: Some(if enabled {
                    theme.colors.on_surface
                } else {
                    alpha(theme.colors.on_surface, 0.38)
                }),
            });
        Element::new(Control {
            checked: checkbox.checked,
            radio: checkbox.radio,
            switch: checkbox.switch,
            switch_icons: checkbox.switch_icons,
            indeterminate: checkbox.indeterminate,
            error: checkbox.error,
            label: label.into(),
            has_label,
            on_toggle: if checkbox.disabled {
                None
            } else {
                checkbox.on_toggle
            },
            width: checkbox.width,
            size: checkbox.size,
            spacing: checkbox.spacing,
        })
    }
}

struct Control<'a, Message> {
    checked: bool,
    radio: bool,
    switch: bool,
    switch_icons: bool,
    indeterminate: bool,
    error: bool,
    label: Element<'a, Message>,
    has_label: bool,
    on_toggle: Option<Box<dyn Fn(bool) -> Message + 'a>>,
    width: Length,
    size: f32,
    spacing: f32,
}

struct State {
    focus: crate::focus::Focus,
    press: Option<Press>,
    selection: Transition,
    mixed: Transition,
    opacity: Transition,
    mark_growth: Transition,
    selected: bool,
    layer: Transition,
    ripple: PressRipple,
    pressure: Transition,
    switch_thumb: Option<Box<SwitchThumb>>,
    hovered: bool,
    enabled: bool,
    hover_enabled: bool,
    motion: Cell<tokens::Motion>,
    mark: RefCell<Option<((f32, f32), Handle)>>,
}

struct Press {
    pointer: Pointer,
    switch_start: Option<f32>,
    drag: Option<f32>,
}

impl Press {
    fn drag_to(&mut self, x: f32, target: Rectangle) {
        // Allow small movements during a tap. Once the thumb starts to move,
        // returning to the original side must not turn the drag back into a tap.
        if let Some(start) = self.switch_start
            && (self.drag.is_some() || (x - start).abs() > 4.0)
        {
            self.drag = Some((0.5 + (x - target.center_x()) / SwitchThumb::TRAVEL).clamp(0.0, 1.0));
        }
    }
}

impl State {
    fn pressed(&self) -> bool {
        self.press.is_some() || self.focus.key.is_some()
    }
}

impl<Message> Control<'_, Message> {
    // A clipped control may never have drawn, so its cached motion preference
    // is not a reliable way to settle it. Preserve its focus and thumb storage.
    fn settle(&self, state: &mut State) {
        state.press = None;
        state.focus.key = None;
        state.hovered = false;
        state.layer = Transition::new(0.0);
        state.ripple = PressRipple::new();
        state.pressure = Transition::new(0.0);
        if let Some(thumb) = state.switch_thumb.as_deref_mut() {
            *thumb = SwitchThumb::new(self.checked, self.switch_icons);
        }
        state.selected = self.checked || self.indeterminate;
        state.selection = Transition::new(f32::from(state.selected));
        state.mixed = Transition::new(f32::from(self.indeterminate));
        state.opacity = Transition::linear(f32::from(state.selected));
        state.mark_growth = Transition::new(1.0);
    }
}

// Separate spatial properties from selection colors. In a spring scheme the
// thumb snaps into its pressed shape, then position and size spring to their
// resting targets on release (including cancellation).
struct SwitchThumb {
    center: Transition,
    diameter: Transition,
}
impl SwitchThumb {
    const TRAVEL: f32 = 20.0;

    fn offset(amount: f32) -> f32 {
        -Self::TRAVEL / 2.0 + Self::TRAVEL * amount
    }

    fn new(checked: bool, icons: bool) -> Self {
        Self {
            center: Transition::new(Self::offset(f32::from(checked))),
            diameter: Transition::new(if checked || icons { 24.0 } else { 16.0 }),
        }
    }
}

impl<Message> Widget<Message, Theme, Renderer> for Control<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }
    fn state(&self) -> tree::State {
        tree::State::new(State {
            focus: crate::focus::Focus::default(),
            press: None,
            selection: Transition::new(f32::from(self.checked || self.indeterminate)),
            mixed: Transition::new(f32::from(self.indeterminate)),
            opacity: Transition::linear(f32::from(self.checked || self.indeterminate)),
            mark_growth: Transition::new(1.0),
            selected: self.checked || self.indeterminate,
            layer: Transition::new(0.0),
            ripple: PressRipple::new(),
            pressure: Transition::new(0.0),
            switch_thumb: self
                .switch
                .then(|| Box::new(SwitchThumb::new(self.checked, self.switch_icons))),
            hovered: false,
            enabled: self.on_toggle.is_some(),
            hover_enabled: true,
            motion: Cell::new(tokens::Motion::default()),
            mark: RefCell::new(None),
        })
    }
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.label)]
    }
    fn diff(&self, tree: &mut Tree) {
        tree.children[0].diff(&self.label);
        let state = tree.state.downcast_mut::<State>();
        let enabled = self.on_toggle.is_some();
        if !enabled || enabled != state.enabled {
            self.settle(state);
            state.focus = crate::focus::Focus::default();
        }
        state.enabled = enabled;
        if self.switch != state.switch_thumb.is_some() {
            state.press = None;
            state.switch_thumb = self
                .switch
                .then(|| Box::new(SwitchThumb::new(self.checked, self.switch_icons)));
        }
    }
    fn size(&self) -> Size<Length> {
        Size::new(self.width, Length::Shrink)
    }
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let limits = limits.width(self.width);
        let target = (if self.switch {
            68.0
        } else {
            self.size + if self.radio { 28.0 } else { 30.0 }
        })
        .max(tokens::size::CHECKBOX_TARGET)
        .min(limits.max().width);
        let target_height = if self.switch { 48.0 } else { target };
        let gap = if self.has_label { self.spacing } else { 0.0 };
        let label = if self.has_label {
            self.label.as_widget_mut().layout(
                &mut tree.children[0],
                renderer,
                &limits.shrink(Size::new(target + gap, 0.0)).loose(),
            )
        } else {
            layout::Node::new(Size::ZERO)
        };
        let content = Size::new(
            target + gap + label.size().width,
            target_height.max(label.size().height),
        );
        let size = limits.resolve(self.width, Length::Shrink, content);
        let label_height = label.size().height;
        layout::Node::with_children(
            size,
            vec![
                layout::Node::new(Size::new(target, target_height))
                    .move_to(Point::new(0.0, (size.height - target_height) / 2.0)),
                label.move_to(Point::new(target + gap, (size.height - label_height) / 2.0)),
            ],
        )
    }
    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if self.on_toggle.is_some() {
            let state = tree.state.downcast_mut::<State>();
            let id = state.focus.id.clone();
            operation.focusable(Some(&id), layout.bounds(), &mut state.focus);
        }
        operation.container(None, layout.bounds());
        operation.traverse(&mut |operation| {
            self.label.as_widget_mut().operate(
                &mut tree.children[0],
                layout.child(1),
                renderer,
                operation,
            )
        });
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
        let Some(on_toggle) = &self.on_toggle else {
            return;
        };
        let state = tree.state.downcast_mut::<State>();
        match event {
            Event::Window(window::Event::Unfocused) => {
                state.focus.key = None;
                state.hover_enabled = false;
                state.press = None;
            }
            // The window cursor can remain at the last contact after lift.
            Event::Touch(_) | Event::Mouse(mouse::Event::CursorLeft) => {
                state.hover_enabled = false;
            }
            Event::Window(window::Event::Focused) | Event::Mouse(_) => {
                state.hover_enabled = true;
            }
            _ => {}
        }
        if !layout.bounds().intersects(viewport) {
            self.settle(state);
            return;
        }
        let now = match event {
            Event::Window(window::Event::RedrawRequested(now)) => *now,
            _ => crate::motion::now(),
        };
        let over = cursor.is_over(layout.bounds()) && cursor.is_over(*viewport);
        let hovered = state.hover_enabled && over;
        let mut changed = state.hovered != hovered;
        state.hovered = hovered;
        let mut cancelled = !over || matches!(event, Event::Window(window::Event::Unfocused));
        use iced::keyboard::{self, key::Named};
        match event {
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(key),
                repeat,
                ..
            }) if state.focus.focused && matches!(key, Named::Enter | Named::Space) => {
                if !repeat && !state.pressed() {
                    state.focus.key = Some(*key);
                    state.ripple.start(now, state.motion.get());
                }
                shell.capture_event();
                changed = true;
            }
            Event::Keyboard(keyboard::Event::KeyReleased {
                key: keyboard::Key::Named(key),
                ..
            }) if state.focus.key == Some(*key) => {
                state.focus.key = None;
                if state.focus.focused && !(self.radio && self.checked) {
                    shell.publish(on_toggle(!self.checked));
                }
                shell.capture_event();
                changed = true;
            }
            _ => {}
        }
        if let Some((pointer, phase)) = gesture(event, cursor) {
            let owns = state
                .press
                .as_ref()
                .is_some_and(|press| press.pointer == pointer);
            match phase {
                Phase::Start(point) if over && !state.pressed() => {
                    state.focus.focused = true;
                    state.focus.visible = false;
                    state.press = Some(Press {
                        pointer,
                        switch_start: (self.switch
                            && pointer != Pointer::Mouse
                            && layout.child(0).bounds().contains(point))
                        .then_some(point.x),
                        drag: None,
                    });
                    if self.switch {
                        state.layer = Transition::new(tokens::state::PRESSED);
                    } else {
                        state.ripple.start(now, state.motion.get());
                    }
                    changed = true;
                    shell.capture_event();
                }
                // A mouse can move out and back in before release. A finger
                // leaving the target cancels its tap, even if it returns.
                Phase::Move(_) if pointer == Pointer::Mouse => {}
                Phase::Move(point) | Phase::End(point) if owns => {
                    let mut press = state.press.take().unwrap();
                    if over {
                        press.drag_to(point.x, layout.child(0).bounds());
                        if matches!(phase, Phase::End(_)) {
                            let next = press.drag.map_or(!self.checked, |v| v >= 0.5);
                            if next != self.checked && !(self.radio && self.checked) {
                                shell.publish(on_toggle(next));
                            }
                        } else {
                            state.press = Some(press);
                        }
                    }
                    changed = true;
                    shell.capture_event();
                }
                Phase::Lost if owns => {
                    state.press = None;
                    changed = true;
                    cancelled = true;
                    if pointer != Pointer::Mouse {
                        shell.capture_event();
                    }
                }
                _ => {}
            }
        }
        let pressing = state.focus.key.is_some()
            || state
                .press
                .as_ref()
                .is_some_and(|press| press.pointer != Pointer::Mouse || over);
        let drag = state.press.as_ref().and_then(|press| press.drag);
        let selected = self.checked || self.indeterminate;
        let duration = if self.radio || self.switch {
            state.motion.get().medium
        } else if selected {
            state.motion.get().checkbox_select
        } else {
            state.motion.get().short
        };
        let curve = if selected {
            [0.05, 0.7, 0.1, 1.0]
        } else {
            [0.3, 0.0, 0.8, 0.15]
        };
        changed |= if let Some(amount) = drag {
            state.selection.set(amount, now, std::time::Duration::ZERO)
        } else if self.radio || self.switch {
            state.selection.set_motion(
                f32::from(selected),
                now,
                duration,
                if self.switch {
                    state.motion.get().effects(crate::MotionSpeed::Fast)
                } else {
                    state.motion.get().spatial(crate::MotionSpeed::Fast)
                },
            )
        } else {
            state
                .selection
                .set_eased(f32::from(selected), now, duration, curve)
        };
        if !self.radio && !self.switch {
            changed |= state
                .opacity
                .set(f32::from(selected), now, state.motion.get().short / 3);
            if selected && !state.selected && !self.indeterminate {
                if state.opacity.value == 0.0 {
                    state.mark_growth = Transition::new(0.0);
                }
                changed |= state.mark_growth.set_eased(1.0, now, duration, curve);
            }
            // Changing the preference also settles an existing check stroke.
            if duration.is_zero() {
                changed |= state.mark_growth.set(1.0, now, duration);
            }
        }
        state.selected = selected;
        // Keep the outgoing mark while fading to unchecked.
        if self.checked || self.indeterminate {
            changed |= state.mixed.set_eased(
                f32::from(self.indeterminate),
                now,
                state.motion.get().checkbox_select,
                [0.05, 0.7, 0.1, 1.0],
            );
        }
        let motion = state.motion.get();
        let spring_switch = self.switch && motion.scheme.is_some();
        changed |= state.pressure.set(
            f32::from(self.switch && pressing),
            now,
            if spring_switch {
                std::time::Duration::ZERO
            } else {
                motion.short
            },
        );
        if spring_switch {
            let thumb = state.switch_thumb.as_mut().expect("switch thumb state");
            let duration = if pressing {
                std::time::Duration::ZERO
            } else {
                motion.medium
            };
            changed |= thumb.center.set_motion(
                SwitchThumb::offset(drag.unwrap_or(f32::from(self.checked))),
                now,
                duration,
                motion.spatial(crate::MotionSpeed::Fast),
            ) | thumb.diameter.set_motion(
                if pressing {
                    28.0
                } else if self.checked || self.switch_icons {
                    24.0
                } else {
                    16.0
                },
                now,
                duration,
                motion.spatial(crate::MotionSpeed::Fast),
            );
        }
        if !pressing {
            state.ripple.release(now, state.motion.get(), cancelled);
        }
        changed |= state.layer.set(
            if self.switch && pressing {
                tokens::state::PRESSED
            } else if hovered {
                tokens::state::HOVER
            } else {
                0.0
            },
            now,
            state.motion.get().short,
        );
        if let Event::Window(window::Event::RedrawRequested(_)) = event {
            // Evaluate every transition; short-circuiting would strand one.
            let mut active = state.selection.tick(now)
                | state.mixed.tick(now)
                | state.opacity.tick(now)
                | state.mark_growth.tick(now)
                | state.layer.tick(now)
                | state.ripple.tick(now, state.motion.get())
                | state.pressure.tick(now);
            if spring_switch {
                let thumb = state.switch_thumb.as_mut().expect("switch thumb state");
                active |= thumb.center.tick(now) | thumb.diameter.tick(now);
            }
            if active {
                shell.request_redraw();
            }
        }
        if self.switch && !spring_switch {
            // Preserve baseline timing and pixels, and seed a subsequently
            // enabled spring scheme from the currently visible geometry.
            let amount = state.selection.value.clamp(0.0, 1.0);
            let idle = if self.switch_icons {
                24.0
            } else {
                16.0 + 8.0 * amount
            };
            let thumb = state.switch_thumb.as_mut().expect("switch thumb state");
            thumb.center = Transition::new(SwitchThumb::offset(amount));
            thumb.diameter = Transition::new(idle + (28.0 - idle) * state.pressure.value);
        }
        if changed {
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
        use iced::advanced::Renderer as _;
        let Some(clip) = layout.bounds().intersection(viewport) else {
            return;
        };
        let state = tree.state.downcast_ref::<State>();
        state.motion.set(theme.effective_motion());
        let enabled = self.on_toggle.is_some();
        let center = layout.child(0).bounds().center();
        let centered = |diameter| {
            Rectangle::new(
                Point::new(center.x - diameter / 2.0, center.y - diameter / 2.0),
                Size::new(diameter, diameter),
            )
        };
        let c = theme.colors;
        let selected = if self.error { c.error } else { c.primary };
        let outline = if !enabled {
            alpha(c.on_surface, 0.38)
        } else if self.error {
            c.error
        } else if state.hovered || state.pressed() || (state.focus.focused && state.focus.visible) {
            c.on_surface
        } else {
            c.on_surface_variant
        };
        let layer_color = if self.error {
            c.error
        } else if self.checked || self.indeterminate {
            c.primary
        } else {
            c.on_surface
        };
        let layer_opacity = if state.focus.focused && state.focus.visible {
            state.layer.value.max(tokens::state::FOCUS)
        } else {
            state.layer.value
        };
        let press_color = if self.error {
            c.error
        } else if self.checked || self.indeterminate {
            c.on_surface
        } else {
            c.primary
        };
        let amount = state.selection.value.clamp(0.0, 1.0);
        renderer.with_layer(clip, |renderer| {
            self.label.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                layout.child(1),
                cursor,
                &clip,
            );
            if enabled && state.focus.focused && state.focus.visible {
                renderer.fill_quad(renderer::Quad {bounds:layout.child(0).bounds().shrink(2.0),border:Border {color:c.primary,width:2.0,radius:tokens::shape::FULL.into()},..Default::default()},iced::Color::TRANSPARENT);
            }
            if self.switch {
                draw_switch(renderer, theme, state, center, enabled, self.checked,self.switch_icons);
                return;
            }
            if enabled {
                renderer.fill_quad(
                    renderer::Quad {
                        bounds: centered(tokens::size::CHECKBOX_STATE_LAYER),
                        border: Border {
                            radius: tokens::shape::FULL.into(),
                            ..Default::default()
                        },
                        ..Default::default()
                    },
                    alpha(layer_color, layer_opacity),
                );
                if state.ripple.opacity.value > 0.0 {
                    renderer.fill_quad(
                        renderer::Quad {
                            bounds: centered(
                                tokens::size::CHECKBOX_STATE_LAYER
                                    * (0.35 + 0.65 * state.ripple.expansion.value),
                            ),
                            border: Border {
                                radius: tokens::shape::FULL.into(),
                                ..Default::default()
                            },
                            ..Default::default()
                        },
                        // Press feedback overlays the persistent hover circle,
                        // matching Material Web's separate hover/ripple layers.
                        alpha(press_color, tokens::state::PRESSED * state.ripple.opacity.value),
                    );
                }
            }
            if self.radio {
                let ink = if !enabled { alpha(c.on_surface, 0.38) } else {
                    crate::theme::mix(outline, selected, amount)
                };
                renderer.fill_quad(renderer::Quad {
                    bounds: centered(self.size),
                    border: Border { radius: tokens::shape::FULL.into(), width: 2.0, color: ink },
                    ..Default::default()
                }, Color::TRANSPARENT);
                if amount > 0.0 {
                    renderer.fill_quad(renderer::Quad {
                        bounds: centered(self.size * 0.5 * amount),
                        border: Border { radius: tokens::shape::FULL.into(), ..Default::default() },
                        ..Default::default()
                    }, ink);
                }
            } else {
            renderer.fill_quad(
                renderer::Quad {
                    bounds: centered(self.size),
                    border: Border {
                        radius: 2.0.into(),
                        width: 2.0,
                        color: alpha(outline, outline.a * (1.0 - state.opacity.value)),
                    },
                    ..Default::default()
                },
                Color::TRANSPARENT,
            );
            if amount > 0.0 {
                let box_bounds = centered(self.size * (0.6 + 0.4 * amount));
                let opacity = state.opacity.value;
                renderer.fill_quad(
                    renderer::Quad {
                        bounds: box_bounds,
                        border: Border {
                            radius: 2.0.into(),
                            ..Default::default()
                        },
                        ..Default::default()
                    },
                    if enabled {
                        alpha(selected, opacity)
                    } else {
                        alpha(c.on_surface, 0.38)
                    },
                );
                let mark_color = if !enabled {
                    c.surface
                } else if self.error {
                    c.on_error
                } else {
                    c.on_primary
                };
                let key = (state.mark_growth.value, state.mixed.value);
                let mut mark = state.mark.borrow_mut();
                if mark.as_ref().is_none_or(|(previous, _)| *previous != key) {
                    let m = state.mixed.value;
                    // Material's two perpendicular bars share their bottom-left
                    // vertex. Only the long bar grows on entry; mixed changes
                    // rotate and shorten both bars without an intermediate swap.
                    let angle = std::f32::consts::FRAC_PI_4 * (1.0-m);
                    let (sin, cos) = angle.sin_cos();
                    let x = 7.0 - 3.0*m;
                    let y = 14.0 - 4.0*m;
                    let long = (128.0_f32.sqrt()*(1.0-m)+10.0*m) * (state.mark_growth.value*(1.0-m)+m);
                    let short = 32.0_f32.sqrt()*(1.0-m)+2.0*m;
                    let svg = format!(
                        r#"<svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 18 18"><g transform="matrix({cos} {} {} {} {x} {y})" fill="black"><rect width="{long}" height="2"/><rect width="2" height="{short}"/></g></svg>"#,
                        -sin, -sin, -cos
                    );
                    *mark = Some((key, Handle::from_memory(svg.into_bytes())));
                }
                // iced's SVG path handles ancestor scroll transforms correctly
                // on both backends. Tiny Skia 0.14 canvas geometry applies its
                // group clipping transform twice at nonzero scroll offsets.
                renderer.draw_svg(
                    Svg::from(&mark.as_ref().unwrap().1).color(mark_color).opacity(opacity),
                    box_bounds,
                    clip,
                );
            }
            }
        });
    }
    fn mouse_interaction(
        &self,
        _: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        _: &Renderer,
    ) -> mouse::Interaction {
        if self.on_toggle.is_some() && cursor.is_over(layout.bounds()) && cursor.is_over(*viewport)
        {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::None
        }
    }
}

fn draw_switch(
    renderer: &mut Renderer,
    theme: &Theme,
    state: &State,
    center: Point,
    enabled: bool,
    checked: bool,
    icons: bool,
) {
    use iced::advanced::Renderer as _;
    let c = theme.colors;
    let spring = theme.effective_motion().scheme.is_some();
    let amount = state.selection.value.clamp(0.0, 1.0);
    let track = Rectangle::new(
        Point::new(center.x - 26.0, center.y - 16.0),
        Size::new(52.0, 32.0),
    );
    let idle_size = if icons { 24.0 } else { 16.0 + 8.0 * amount };
    let (offset, diameter) = if spring {
        let thumb = state.switch_thumb.as_ref().expect("switch thumb state");
        // Keep real spatial overshoot. Only physical track containment limits
        // extreme custom springs; resting endpoints are not clipping bounds.
        let diameter = thumb.diameter.value.clamp(0.0, 32.0);
        let edge = 26.0 - diameter / 2.0;
        (thumb.center.value.clamp(-edge, edge), diameter)
    } else {
        (
            SwitchThumb::offset(amount),
            idle_size + (28.0 - idle_size) * state.pressure.value,
        )
    };
    let thumb_center = Point::new(center.x + offset, center.y);
    let thumb_bounds = |size| {
        Rectangle::new(
            Point::new(thumb_center.x - size / 2.0, thumb_center.y - size / 2.0),
            Size::new(size, size),
        )
    };
    let track_color = if enabled {
        crate::theme::mix(c.surface_container_highest, c.primary, amount)
    } else {
        alpha(
            crate::theme::mix(c.surface_container_highest, c.on_surface, amount),
            0.12,
        )
    };
    renderer.fill_quad(
        renderer::Quad {
            bounds: track,
            border: Border {
                radius: tokens::shape::FULL.into(),
                width: 2.0 * (1.0 - amount),
                color: if enabled {
                    c.outline
                } else {
                    alpha(c.on_surface, 0.12)
                },
            },
            ..Default::default()
        },
        track_color,
    );
    if enabled {
        renderer.fill_quad(
            renderer::Quad {
                bounds: thumb_bounds(40.0),
                border: Border {
                    radius: tokens::shape::FULL.into(),
                    ..Default::default()
                },
                ..Default::default()
            },
            alpha(
                crate::theme::mix(c.on_surface, c.primary, amount),
                if state.focus.focused && state.focus.visible {
                    state.layer.value.max(tokens::state::FOCUS)
                } else {
                    state.layer.value
                },
            ),
        );
    }
    let thumb_color = if enabled {
        let interaction = if state.focus.focused && state.focus.visible {
            1.0
        } else {
            (state.layer.value / tokens::state::HOVER).clamp(0.0, 1.0)
        };
        crate::theme::mix(
            crate::theme::mix(c.outline, c.on_surface_variant, interaction),
            crate::theme::mix(c.on_primary, c.primary_container, interaction),
            amount,
        )
    } else if checked {
        c.surface
    } else {
        alpha(c.on_surface, 0.38)
    };
    renderer.fill_quad(
        renderer::Quad {
            bounds: thumb_bounds(diameter),
            border: Border {
                radius: tokens::shape::FULL.into(),
                ..Default::default()
            },
            ..Default::default()
        },
        thumb_color,
    );
    if icons {
        use iced::advanced::svg::{Handle, Renderer as _, Svg};
        static MARKS: std::sync::OnceLock<[Handle; 2]> = std::sync::OnceLock::new();
        let handles=MARKS.get_or_init(||["M5 5 L19 19 M19 5 L5 19","M4 12 L9 17 L20 6"].map(|path|Handle::from_memory(format!("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24'><path d='{path}' fill='none' stroke='black' stroke-width='2' stroke-linecap='round' stroke-linejoin='round'/></svg>").into_bytes())));
        for (index, opacity) in [(0, 1.0 - amount), (1, amount)] {
            renderer.draw_svg(
                Svg::from(&handles[index])
                    .color(if enabled {
                        crate::theme::mix(
                            c.surface_container_highest,
                            c.on_primary_container,
                            amount,
                        )
                    } else {
                        crate::theme::mix(c.surface_container_highest, c.on_surface, amount)
                    })
                    .opacity(opacity * if enabled { 1.0 } else { 0.38 }),
                thumb_bounds(16.0),
                track,
            );
        }
    }
}
