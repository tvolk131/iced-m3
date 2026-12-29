//! Persistent sheet host with finite, reversible motion and modal input isolation.
mod handle;
use crate::{Element, Theme, motion::Transition, tokens};
use iced::advanced::{
    Clipboard, Layout, Overlay, Shell, Widget, layout, overlay, renderer,
    widget::{Operation, Tree, tree},
};
use iced::{
    Border, Event, Length, Rectangle, Renderer, Size, Vector, keyboard, mouse, widget, window,
};
use std::cell::Cell;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Placement {
    Side,
    Start,
    Bottom,
}

/// Application-owned visibility; keep this value and its content in [`host`]
/// while closed so exit motion, scroll position and child state are preserved.
/// See the [rendered examples](crate::guide::components::side_sheet).
pub struct Sheet<'a, Message> {
    content: Element<'a, Message>,
    placement: Placement,
    modal: bool,
    open: bool,
    width: f32,
    height: f32,
    dismiss: Option<Message>,
    outside: bool,
    escape: bool,
    on_height: Option<Box<dyn Fn(f32) -> Message + 'a>>,
    snaps: Vec<f32>,
    detached: bool,
    handle: Option<handle::Geometry>,
}
/// A standard right-side sheet that reserves space beside the main content.
/// Use `.modal()` to show it over a scrim instead.
#[cfg_attr(iced_m3_doc_media, doc = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/generated/side_sheet-primary.md")))]
pub fn side_sheet<'a, Message: 'a>(content: impl Into<Element<'a, Message>>) -> Sheet<'a, Message> {
    Sheet::new(content, Placement::Side)
}
/// A modal bottom sheet, centered and capped at 640px wide by default.
/// See the [component showcase](crate::guide::components::side_sheet) for rendered family examples.
pub fn bottom_sheet<'a, Message: 'a>(
    content: impl Into<Element<'a, Message>>,
) -> Sheet<'a, Message> {
    Sheet::new(content, Placement::Bottom)
}
/// Internal navigation host: the rail supplies its own padding and scrolling.
pub(crate) fn navigation_panel<'a, Message: 'a>(
    content: impl Into<Element<'a, Message>>,
) -> Sheet<'a, Message> {
    Sheet {
        content: content.into(),
        placement: Placement::Start,
        modal: true,
        open: false,
        width: 280.0,
        height: 0.0,
        dismiss: None,
        outside: true,
        escape: true,
        on_height: None,
        snaps: Vec::new(),
        detached: false,
        handle: None,
    }
}
impl<'a, Message: 'a> Sheet<'a, Message> {
    fn new(content: impl Into<Element<'a, Message>>, placement: Placement) -> Self {
        let content = widget::scrollable(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .direction(widget::scrollable::Direction::Vertical(
                widget::scrollable::Scrollbar::new()
                    .width(4)
                    .scroller_width(4)
                    .spacing(8),
            ));
        Self {
            content: content.into(),
            placement,
            modal: placement == Placement::Bottom,
            open: false,
            width: if placement == Placement::Side {
                tokens::size::SIDE_SHEET
            } else {
                tokens::size::BOTTOM_SHEET_MAX
            },
            height: tokens::size::BOTTOM_SHEET_HEIGHT,
            dismiss: None,
            outside: true,
            escape: true,
            on_height: None,
            snaps: Vec::new(),
            detached: false,
            handle: None,
        }
    }
    /// Leave a 16px gap around the bottom and sides and round all corners.
    /// The gap shrinks in tiny hosts. Side sheets ignore this setting.
    pub fn detached(mut self, detached: bool) -> Self {
        self.detached = detached;
        self
    }
    /// Enable a 48px bottom-sheet handle. Drag to resize, or click or press
    /// Enter/Space on the focused handle to cycle heights. Apply the message
    /// to [`Self::height`] when rebuilding the view.
    pub fn on_height(mut self, handler: impl Fn(f32) -> Message + 'a) -> Self {
        self.on_height = Some(Box::new(handler));
        self
    }
    /// Heights are sorted, deduplicated and clamped to the available space.
    /// Without presets, drags are continuous and activation toggles between
    /// half and full available height.
    pub fn snap_points(mut self, heights: impl IntoIterator<Item = f32>) -> Self {
        self.snaps = heights
            .into_iter()
            .filter(|h| h.is_finite() && *h >= handle::MIN_HEIGHT)
            .collect();
        self.snaps.sort_by(f32::total_cmp);
        self.snaps.dedup();
        self
    }
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }
    pub fn standard(mut self) -> Self {
        self.modal = false;
        self
    }
    pub fn modal(mut self) -> Self {
        self.modal = true;
        self
    }
    pub fn on_dismiss(mut self, message: Message) -> Self {
        self.dismiss = Some(message);
        self
    }
    /// Applies to modal sheets. Standard sheets keep outside content interactive.
    pub fn dismiss_on_outside(mut self, enabled: bool) -> Self {
        self.outside = enabled;
        self
    }
    pub fn dismiss_on_escape(mut self, enabled: bool) -> Self {
        self.escape = enabled;
        self
    }
    /// Desired side width or maximum bottom width, clamped to the host.
    pub fn width(mut self, width: f32) -> Self {
        if width.is_finite() && width > 0.0 {
            self.width = width;
        }
        self
    }
    /// Desired bottom-sheet height, clamped to leave room above the scrim.
    /// Side sheets always fill the host height.
    pub fn height(mut self, height: f32) -> Self {
        if height.is_finite() && height > 0.0 {
            self.height = height;
        }
        self
    }
    fn gap(&self, size: Size) -> f32 {
        if self.detached && self.placement == Placement::Bottom {
            16.0_f32.min(size.width / 8.).min(size.height / 8.)
        } else {
            0.0
        }
    }
    fn max_height(&self, size: Size) -> f32 {
        (size.height - 56.0_f32.min(size.height / 4.0) - self.gap(size)).max(0.0)
    }
    fn focus_on_open(&self) -> bool {
        self.open && self.modal && (self.placement == Placement::Start || self.handle.is_some())
    }
    fn bounds(&self, size: Size, progress: f32) -> Rectangle {
        match self.placement {
            Placement::Side | Placement::Start => {
                let width = self
                    .width
                    .min((size.width - 56.0_f32.min(size.width / 4.0)).max(0.0));
                Rectangle {
                    x: if self.placement == Placement::Start {
                        -width * (1.0 - progress)
                    } else {
                        size.width - width * progress
                    },
                    y: 0.0,
                    width,
                    height: size.height,
                }
            }
            Placement::Bottom => {
                let gap = self.gap(size);
                let width = self.width.min((size.width - gap * 2.).max(0.0));
                let height = if self.handle.is_some() {
                    self.height.max(handle::MIN_HEIGHT)
                } else {
                    self.height
                }
                .min(self.max_height(size));
                Rectangle {
                    x: (size.width - width) / 2.0,
                    y: size.height - (height + gap) * progress,
                    width,
                    height,
                }
            }
        }
    }
    fn layout_content(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        size: Size,
        progress: f32,
    ) -> layout::Node {
        let bounds = self.bounds(size, progress);
        if let Some(handle) = &self.handle {
            handle.set(
                bounds.height,
                self.max_height(size),
                self.open && progress >= 0.999,
            );
        }
        self.content
            .as_widget_mut()
            .layout(
                tree,
                renderer,
                &layout::Limits::new(bounds.size(), bounds.size()),
            )
            .move_to(bounds.position())
    }
    fn draw(
        &self,
        tree: &Tree,
        shadow: &crate::elevation::Cache,
        renderer: &mut Renderer,
        theme: &Theme,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        use iced::advanced::Renderer as _;
        let bounds = layout.bounds();
        let Some(clip) = bounds.intersection(viewport) else {
            return;
        };
        let radius = match (self.placement, self.modal) {
            (Placement::Side, true) => theme.shapes.left(crate::ShapeScale::Large),
            (Placement::Start, _) => theme.shapes.right(crate::ShapeScale::Large),
            (Placement::Bottom, _) if self.detached => {
                theme.shapes.corners(crate::ShapeScale::ExtraLarge)
            }
            (Placement::Bottom, _) => theme.shapes.top(crate::ShapeScale::ExtraLarge),
            _ => 0.0.into(),
        };
        crate::elevation::draw(
            renderer,
            theme,
            bounds,
            radius,
            if self.placement == Placement::Bottom || self.modal {
                1.0
            } else {
                0.0
            },
            *viewport,
            shadow,
        );
        // Separate renderer layers ensure the opaque surface covers background
        // text/SVG primitives on both Tiny Skia and wgpu.
        renderer.with_layer(*viewport, |renderer| {
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border: Border {
                        radius,
                        ..Default::default()
                    },
                    ..Default::default()
                },
                if self.modal || self.placement == Placement::Bottom {
                    theme.colors.surface_container_low
                } else {
                    theme.colors.surface
                },
            );
            if !self.modal && !(self.detached && self.placement == Placement::Bottom) {
                renderer.fill_quad(
                    renderer::Quad {
                        bounds: Rectangle {
                            width: if self.placement == Placement::Bottom {
                                bounds.width
                            } else {
                                tokens::size::OUTLINE
                            },
                            height: if self.placement == Placement::Bottom {
                                tokens::size::OUTLINE
                            } else {
                                bounds.height
                            },
                            ..bounds
                        },
                        ..Default::default()
                    },
                    theme.colors.outline_variant,
                );
            }
        });
        renderer.with_layer(clip, |renderer| {
            self.content.as_widget().draw(
                tree,
                renderer,
                theme,
                &renderer::Style {
                    text_color: theme.colors.on_surface,
                },
                layout,
                cursor,
                &clip,
            );
        });
    }
}

/// Place at the root, inside any dialog host. The host fills available space.
/// Always retain it, using `sheet.open(false)` to close; no animation messages or
/// subscriptions are required. Modal sheets block input until their exit ends.
pub fn host<'a, Message: Clone + 'a>(
    background: impl Into<Element<'a, Message>>,
    mut sheet: Sheet<'a, Message>,
) -> Element<'a, Message> {
    if sheet.placement != Placement::Start {
        let mut padding = iced::Padding::from(tokens::spacing::LG);
        let header: Element<'a, Message> = if sheet.placement == Placement::Bottom
            && let Some(on_height) = sheet.on_height.take()
        {
            let geometry = handle::Geometry::default();
            sheet.handle = Some(geometry.clone());
            padding.top = 0.0;
            Element::new(handle::Handle {
                geometry,
                on_height,
                snaps: std::mem::take(&mut sheet.snaps),
                dismiss: sheet.dismiss.clone(),
            })
        } else {
            widget::space().height(0).into()
        };
        let body = widget::container(sheet.content)
            .padding(padding)
            .width(Length::Fill)
            .height(Length::Fill);
        // Keep the scrollable in slot one when a handle is added or removed.
        sheet.content = widget::Column::from_vec(vec![header, body.into()])
            .width(Length::Fill)
            .height(Length::Fill)
            .into();
    }
    Element::new(Host {
        background: background.into(),
        sheet,
    })
}
struct Host<'a, Message> {
    background: Element<'a, Message>,
    sheet: Sheet<'a, Message>,
}
struct State {
    shadow: crate::elevation::Cache,
    progress: Transition,
    motion: Cell<tokens::Motion>,
    was_open: bool,
    was_modal: bool,
    cancel_content: bool,
    content_suspended: bool,
    cancel_background: bool,
    background_suspended: bool,
    modal_press: Option<(Pointer, bool)>,
    inactive: bool,
    had_handle: bool,
    focus_pending: bool,
}
impl State {
    fn present(&self, open: bool) -> bool {
        open || self.progress.value > 0.0
    }
}
impl<'s, Message: Clone + 's> Widget<Message, Theme, Renderer> for Host<'s, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }
    fn state(&self) -> tree::State {
        tree::State::new(State {
            shadow: Default::default(),
            progress: Transition::standard(0.0),
            motion: Cell::new(tokens::Motion::default()),
            was_open: self.sheet.open,
            was_modal: self.sheet.modal,
            cancel_content: false,
            content_suspended: false,
            cancel_background: self.sheet.open && self.sheet.modal,
            background_suspended: false,
            modal_press: None,
            inactive: false,
            had_handle: self.sheet.handle.is_some(),
            focus_pending: self.sheet.focus_on_open(),
        })
    }
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.background), Tree::new(&self.sheet.content)]
    }
    fn diff(&self, tree: &mut Tree) {
        tree.children[0].diff(&self.background);
        tree.children[1].diff(&self.sheet.content);
        let state = tree.state.downcast_mut::<State>();
        if state.was_open != self.sheet.open
            || state.was_modal != self.sheet.modal
            || state.had_handle != self.sheet.handle.is_some()
        {
            state.modal_press = None;
            state.focus_pending = self.sheet.focus_on_open();
            state.cancel_content |=
                !self.sheet.open || (state.had_handle && state.was_modal != self.sheet.modal);
            state.had_handle = self.sheet.handle.is_some();
            state.cancel_background |= self.sheet.open && self.sheet.modal;
            state.was_open = self.sheet.open;
            state.was_modal = self.sheet.modal;
        }
    }
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let size = limits.resolve(Length::Fill, Length::Fill, Size::ZERO);
        let progress = tree.state.downcast_ref::<State>().progress.value;
        let panel = self
            .sheet
            .layout_content(&mut tree.children[1], renderer, size, progress);
        let background_size = Size::new(
            if !self.sheet.modal && self.sheet.placement == Placement::Side {
                self.sheet.bounds(size, progress).x
            } else {
                size.width
            },
            if !self.sheet.modal && self.sheet.placement == Placement::Bottom {
                self.sheet.bounds(size, progress).y
            } else {
                size.height
            },
        );
        let background = self.background.as_widget_mut().layout(
            &mut tree.children[0],
            renderer,
            &layout::Limits::new(background_size, background_size),
        );
        layout::Node::with_children(size, vec![background, panel])
    }
    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let present = tree.state.downcast_ref::<State>().present(self.sheet.open);
        if !(self.sheet.modal && present) {
            operation.container(None, layout.bounds());
            operation.traverse(&mut |op| {
                self.background.as_widget_mut().operate(
                    &mut tree.children[0],
                    layout.child(0),
                    renderer,
                    op,
                );
                if self.sheet.open {
                    self.sheet.content.as_widget_mut().operate(
                        &mut tree.children[1],
                        layout.child(1),
                        renderer,
                        op,
                    );
                }
            });
        }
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
        let state = tree.state.downcast_mut::<State>();
        if let Some(focused) = crate::activity::window_focus(event) {
            state.inactive = !focused;
        }
        if matches!(event, Event::Window(window::Event::Unfocused)) {
            state.modal_press = None;
        }
        let now = match event {
            Event::Window(window::Event::RedrawRequested(now)) => *now,
            _ => crate::motion::now(),
        };
        let before = state.progress.value;
        let motion = state.motion.get();
        let changed = state.progress.set(
            f32::from(self.sheet.open),
            now,
            if self.sheet.open {
                motion.sheet_enter
            } else {
                motion.sheet_exit
            },
        );
        // Keyboard focus controls input suspension, not the visual clock.
        if state.progress.tick(now) || changed {
            shell.request_redraw();
        }
        if state.progress.value != before {
            shell.invalidate_layout();
        }
        // Cancellation flags survive even an entire open/close between redraws.
        // This prevents a covered background press from activating on release.
        if state.cancel_content {
            state.cancel_content = false;
            state.content_suspended = true;
            cancel(
                &mut self.sheet.content,
                &mut tree.children[1],
                layout.child(1),
                renderer,
                clipboard,
                viewport,
            );
        }
        if state.cancel_background {
            state.cancel_background = false;
            state.background_suspended = true;
            cancel(
                &mut self.background,
                &mut tree.children[0],
                layout.child(0),
                renderer,
                clipboard,
                viewport,
            );
        }
        let present = state.present(self.sheet.open);
        let blocked = self.sheet.modal && present;
        if self.sheet.open
            && !self.sheet.modal
            && state.content_suspended
            && !state.inactive
            && !crate::activity::is_covered()
        {
            state.content_suspended = false;
            crate::activity::interaction(|| {
                self.sheet.content.as_widget_mut().update(
                    &mut tree.children[1],
                    &Event::Window(window::Event::Focused),
                    layout.child(1),
                    cursor,
                    renderer,
                    clipboard,
                    shell,
                    viewport,
                );
            });
        }
        if !blocked && state.background_suspended && !crate::activity::is_covered() {
            state.background_suspended = false;
            if !state.inactive {
                crate::activity::interaction(|| {
                    self.background.as_widget_mut().update(
                        &mut tree.children[0],
                        &Event::Window(window::Event::Focused),
                        layout.child(0),
                        cursor,
                        renderer,
                        clipboard,
                        shell,
                        viewport,
                    );
                });
            }
        }
        if blocked {
            crate::activity::update_covered(
                &mut self.background,
                &mut tree.children[0],
                event,
                layout.child(0),
                renderer,
                clipboard,
                shell,
                viewport,
                !state.inactive,
            );
            // An enclosing root dialog sends focus events directly to this
            // widget while hiding our overlay. Forward those to its content too.
            if matches!(
                event,
                Event::Window(window::Event::Focused | window::Event::Unfocused)
            ) {
                self.sheet.content.as_widget_mut().update(
                    &mut tree.children[1],
                    event,
                    layout.child(1),
                    mouse::Cursor::Unavailable,
                    renderer,
                    clipboard,
                    shell,
                    viewport,
                );
            }
            if is_input(event) {
                shell.capture_event();
            }
            return;
        }
        if self.sheet.open {
            self.sheet.content.as_widget_mut().update(
                &mut tree.children[1],
                event,
                layout.child(1),
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
            if !shell.is_event_captured() && is_escape(event) && self.sheet.escape {
                if let Some(message) = &self.sheet.dismiss {
                    shell.publish(message.clone());
                }
                shell.capture_event();
            }
        }
        if shell.is_event_captured() {
            return;
        }
        self.background.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout.child(0),
            cursor,
            renderer,
            clipboard,
            shell,
            &layout.child(0).bounds(),
        );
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
        let state = tree.state.downcast_ref::<State>();
        state.motion.set(theme.effective_motion());
        let present = state.present(self.sheet.open);
        renderer.with_layer(*viewport, |renderer| {
            self.background.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                layout.child(0),
                if self.sheet.modal && present {
                    mouse::Cursor::Unavailable
                } else {
                    cursor
                },
                viewport,
            );
        });
        if present && !self.sheet.modal {
            self.sheet.draw(
                &tree.children[1],
                &state.shadow,
                renderer,
                theme,
                layout.child(1),
                if self.sheet.open {
                    cursor
                } else {
                    mouse::Cursor::Unavailable
                },
                viewport,
            );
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
        if self.sheet.modal && tree.state.downcast_ref::<State>().present(self.sheet.open) {
            return mouse::Interaction::None;
        }
        if self.sheet.open && cursor.is_over(layout.child(1).bounds()) {
            return self.sheet.content.as_widget().mouse_interaction(
                &tree.children[1],
                layout.child(1),
                cursor,
                viewport,
                renderer,
            );
        }
        self.background.as_widget().mouse_interaction(
            &tree.children[0],
            layout.child(0),
            cursor,
            viewport,
            renderer,
        )
    }
    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let state = tree.state.downcast_mut::<State>();
        if self.sheet.modal && state.present(self.sheet.open) {
            return Some(overlay::Element::new(Box::new(SheetOverlay {
                sheet: &mut self.sheet,
                tree: &mut tree.children[1],
                state,
            })));
        }
        let (background, content) = tree.children.split_at_mut(1);
        let mut overlays = Vec::new();
        if let Some(overlay) = self.background.as_widget_mut().overlay(
            &mut background[0],
            layout.child(0),
            renderer,
            viewport,
            translation,
        ) {
            overlays.push(overlay);
        }
        if self.sheet.open
            && let Some(overlay) = self.sheet.content.as_widget_mut().overlay(
                &mut content[0],
                layout.child(1),
                renderer,
                viewport,
                translation,
            )
        {
            overlays.push(overlay);
        }
        if overlays.is_empty() {
            None
        } else {
            Some(overlay::Group::with_children(overlays).overlay())
        }
    }
}
fn cancel<Message>(
    content: &mut Element<'_, Message>,
    tree: &mut Tree,
    layout: Layout<'_>,
    renderer: &Renderer,
    clipboard: &mut dyn Clipboard,
    viewport: &Rectangle,
) {
    crate::activity::interaction(|| {
        content.as_widget_mut().update(
            tree,
            &Event::Window(window::Event::Unfocused),
            layout,
            mouse::Cursor::Unavailable,
            renderer,
            clipboard,
            &mut Shell::new(&mut Vec::new()),
            viewport,
        );
    });
}
struct SheetOverlay<'a, 'b, Message> {
    sheet: &'a mut Sheet<'b, Message>,
    tree: &'a mut Tree,
    state: &'a mut State,
}
impl<'s, Message: Clone + 's> Overlay<Message, Theme, Renderer> for SheetOverlay<'_, 's, Message> {
    fn layout(&mut self, renderer: &Renderer, bounds: Size) -> layout::Node {
        layout::Node::with_children(
            bounds,
            vec![
                self.sheet
                    .layout_content(self.tree, renderer, bounds, self.state.progress.value),
            ],
        )
    }
    fn operate(&mut self, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        if self.sheet.open {
            self.sheet.content.as_widget_mut().operate(
                self.tree,
                layout.child(0),
                renderer,
                operation,
            );
        }
    }
    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        if self.state.cancel_content {
            self.state.cancel_content = false;
            self.state.content_suspended = true;
            cancel(
                &mut self.sheet.content,
                self.tree,
                layout.child(0),
                renderer,
                clipboard,
                &layout.bounds(),
            );
        }
        if self.sheet.open
            && self.state.content_suspended
            && !self.state.inactive
            && !crate::activity::is_covered()
        {
            self.state.content_suspended = false;
            crate::activity::interaction(|| {
                self.sheet.content.as_widget_mut().update(
                    self.tree,
                    &Event::Window(window::Event::Focused),
                    layout.child(0),
                    cursor,
                    renderer,
                    clipboard,
                    shell,
                    &layout.bounds(),
                );
            });
        }

        if self.state.focus_pending && self.sheet.open {
            self.state.focus_pending = false;
            crate::focus::select(
                &mut self.sheet.content,
                self.tree,
                layout.child(0),
                renderer,
                0,
            );
            shell.request_redraw();
        }
        if crate::focus::tab(
            &mut self.sheet.content,
            self.tree,
            layout.child(0),
            renderer,
            event,
            shell,
        ) {
            return;
        }
        if matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(_))
                | Event::Touch(iced::touch::Event::FingerPressed { .. })
        ) {
            crate::focus::clear(
                &mut self.sheet.content,
                self.tree,
                layout.child(0),
                renderer,
            );
        }
        if is_escape(event) {
            if self.sheet.open
                && self.sheet.escape
                && let Some(message) = &self.sheet.dismiss
            {
                shell.publish(message.clone());
            }
            shell.capture_event();
            return;
        }
        let panel = layout.child(0).bounds();
        match pointer_event(event, cursor) {
            Some(Phase::Down(pointer, p)) if self.sheet.open => {
                self.state
                    .modal_press
                    .get_or_insert((pointer, !panel.contains(p)));
            }
            Some(Phase::Up(pointer, p)) => {
                if let Some((_, true)) = self.state.modal_press.take_if(|(id, _)| *id == pointer)
                    && !panel.contains(p)
                    && self.sheet.open
                    && self.sheet.outside
                    && let Some(message) = &self.sheet.dismiss
                {
                    shell.publish(message.clone());
                }
            }
            Some(Phase::Lost(pointer)) => {
                self.state.modal_press.take_if(|(id, _)| *id == pointer);
            }
            _ if matches!(event, Event::Window(window::Event::Unfocused)) => {
                self.state.modal_press = None;
            }
            _ => {}
        }
        if self.sheet.open {
            self.sheet.content.as_widget_mut().update(
                self.tree,
                event,
                layout.child(0),
                cursor,
                renderer,
                clipboard,
                shell,
                &layout.bounds(),
            );
        }
        if is_input(event) {
            shell.capture_event();
        }
    }
    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        use iced::advanced::Renderer as _;
        renderer.with_layer(layout.bounds(), |renderer| {
            let mut scrim = crate::theme::alpha(theme.colors.scrim, theme.colors.scrim.a * 0.32);
            scrim.a *= self.state.progress.value;
            renderer.fill_quad(
                renderer::Quad {
                    bounds: layout.bounds(),
                    ..Default::default()
                },
                scrim,
            );
        });
        if self.state.progress.value > 0.0 {
            self.sheet.draw(
                self.tree,
                &self.state.shadow,
                renderer,
                theme,
                layout.child(0),
                if self.sheet.open {
                    cursor
                } else {
                    mouse::Cursor::Unavailable
                },
                &layout.bounds(),
            );
        }
    }
    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        if self.sheet.open {
            self.sheet.content.as_widget().mouse_interaction(
                self.tree,
                layout.child(0),
                cursor,
                &layout.bounds(),
                renderer,
            )
        } else {
            mouse::Interaction::None
        }
    }
    fn overlay<'a>(
        &'a mut self,
        layout: Layout<'a>,
        renderer: &Renderer,
    ) -> Option<overlay::Element<'a, Message, Theme, Renderer>> {
        if self.sheet.open {
            self.sheet.content.as_widget_mut().overlay(
                self.tree,
                layout.child(0),
                renderer,
                &layout.bounds(),
                Vector::ZERO,
            )
        } else {
            None
        }
    }
}
// Sheets live at the root. Both the scrim and handle must match a release
// to its original pointer, including when another finger is on the screen.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Pointer {
    Mouse,
    Finger(iced::touch::Finger),
}

#[derive(Clone, Copy)]
enum Phase {
    Down(Pointer, iced::Point),
    Move(Pointer, iced::Point),
    Up(Pointer, iced::Point),
    Lost(Pointer),
}

fn pointer_event(event: &Event, cursor: mouse::Cursor) -> Option<Phase> {
    use Pointer::{Finger, Mouse};
    use iced::touch;
    Some(match *event {
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
            Phase::Down(Mouse, cursor.position()?)
        }
        Event::Mouse(mouse::Event::CursorMoved { position }) => Phase::Move(Mouse, position),
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => cursor
            .position()
            .map_or(Phase::Lost(Mouse), |p| Phase::Up(Mouse, p)),
        Event::Mouse(mouse::Event::CursorLeft) => Phase::Lost(Mouse),
        Event::Touch(touch::Event::FingerPressed { id, position }) => {
            Phase::Down(Finger(id), position)
        }
        Event::Touch(touch::Event::FingerMoved { id, position }) => {
            Phase::Move(Finger(id), position)
        }
        Event::Touch(touch::Event::FingerLifted { id, position }) => {
            Phase::Up(Finger(id), position)
        }
        Event::Touch(touch::Event::FingerLost { id, .. }) => Phase::Lost(Finger(id)),
        _ => return None,
    })
}

fn is_input(event: &Event) -> bool {
    !matches!(event, Event::Window(_))
}
fn is_escape(event: &Event) -> bool {
    matches!(
        event,
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(keyboard::key::Named::Escape),
            ..
        })
    )
}
