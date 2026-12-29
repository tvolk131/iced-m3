//! Controlled search bar with an expanding, scrollable search view.
use crate::{
    Button, ButtonVariant, Element, Recipe, Theme, TypeScale, glyph::Glyph, motion::Transition,
    tokens,
};
use iced::advanced::{
    Clipboard, Layout, Overlay, Shell, Widget, layout, overlay, renderer,
    widget::{Operation, Tree, tree},
};
use iced::{
    Alignment, Border, Color, Event, Length, Point, Rectangle, Renderer, Size, Vector, keyboard,
    mouse, widget, window,
};
use std::{cell::Cell, rc::Rc};

/// Keep the bar mounted when closed to preserve editing/scroll state and exit motion.
/// Results, query, and visibility belong to the application. The view captures
/// outside input; Escape, the back button, and outside clicks request dismissal.
/// See the [rendered examples](crate::guide::components::search_bar).
pub struct Search<'a, Message> {
    typography: crate::Typography,
    recipe: Option<Recipe>,
    trailing: Vec<Element<'a, Message>>,
    app_bar_scrolled: Option<bool>,
    placeholder: String,
    value: String,
    results: Element<'a, Message>,
    open: bool,
    on_open: Option<Message>,
    on_close: Option<Message>,
    on_input: Option<Rc<dyn Fn(String) -> Message + 'a>>,
    on_submit: Option<Message>,
    width: Length,
    height: f32,
    full_screen: Option<bool>,
}
#[cfg_attr(iced_m3_doc_media, doc = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/generated/search_bar-primary.md")))]
pub fn search_bar<'a, Message: 'a>(
    placeholder: impl Into<String>,
    value: &str,
) -> Search<'a, Message> {
    Search {
        typography: crate::Typography::default(),
        recipe: None,
        trailing: Vec::new(),
        app_bar_scrolled: None,
        placeholder: placeholder.into(),
        value: value.into(),
        results: widget::space().into(),
        open: false,
        on_open: None,
        on_close: None,
        on_input: None,
        on_submit: None,
        width: Length::Fill,
        height: 400.0,
        full_screen: None,
    }
}
impl<'a, Message: 'a> Search<'a, Message> {
    /// Contained search with a separate rounded header and expanding margins,
    /// or the baseline divided search view.
    pub fn recipe(mut self, recipe: Recipe) -> Self {
        self.recipe = Some(recipe);
        self
    }
    /// An independent action inside the closed search bar. Use short icon
    /// buttons and keep room for the query. Focused search has its own controls.
    pub fn trailing(mut self, content: impl Into<Element<'a, Message>>) -> Self {
        self.trailing.push(content.into());
        self
    }
    pub(crate) fn with_typography(mut self, typography: crate::Typography) -> Self {
        self.typography = typography;
        self
    }
    pub fn results(mut self, results: impl Into<Element<'a, Message>>) -> Self {
        self.results = results.into();
        self
    }
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }
    pub fn on_open(mut self, message: Message) -> Self {
        self.on_open = Some(message);
        self
    }
    pub fn on_close(mut self, message: Message) -> Self {
        self.on_close = Some(message);
        self
    }
    pub fn on_input(mut self, callback: impl Fn(String) -> Message + 'a) -> Self {
        self.on_input = Some(Rc::new(callback));
        self
    }
    pub fn on_submit(mut self, message: Message) -> Self {
        self.on_submit = Some(message);
        self
    }
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }
    /// Desired docked height, clamped to the window. The default is 400px.
    pub fn height(mut self, height: f32) -> Self {
        if height.is_finite() && height >= 56.0 {
            self.height = height;
        }
        self
    }
    /// Override automatic full-window presentation below a 600px window width.
    pub fn full_screen(mut self, full_screen: bool) -> Self {
        self.full_screen = Some(full_screen);
        self
    }
}
/// A global search entry with optional actions outside the search field.
/// Configure the controlled query, results and in-field actions on [`Search`].
pub struct SearchAppBar<'a, Message> {
    search: Search<'a, Message>,
    leading: Option<Element<'a, Message>>,
    actions: Vec<Element<'a, Message>>,
    scrolled: bool,
}

/// Place a search field in a 64px app bar. Defaults to contained search.
pub fn search_app_bar<Message>(search: Search<'_, Message>) -> SearchAppBar<'_, Message> {
    SearchAppBar {
        search,
        leading: None,
        actions: Vec::new(),
        scrolled: false,
    }
}
impl<'a, Message> SearchAppBar<'a, Message> {
    pub fn leading(mut self, content: impl Into<Element<'a, Message>>) -> Self {
        self.leading = Some(content.into());
        self
    }
    pub fn action(mut self, content: impl Into<Element<'a, Message>>) -> Self {
        self.actions.push(content.into());
        self
    }
    pub fn scrolled(mut self, scrolled: bool) -> Self {
        self.scrolled = scrolled;
        self
    }
}
impl<'a, Message: Clone + 'a> From<SearchAppBar<'a, Message>> for Element<'a, Message> {
    fn from(mut bar: SearchAppBar<'a, Message>) -> Self {
        let mut row = widget::Row::new().align_y(Alignment::Center).spacing(4);
        if let Some(leading) = bar.leading {
            row = row.push(leading);
        }
        bar.search.app_bar_scrolled = Some(bar.scrolled);
        row = row.push(widget::container(bar.search).center_x(Length::Fill));
        if !bar.actions.is_empty() {
            row = row.push(widget::Row::with_children(bar.actions).align_y(Alignment::Center));
        }
        widget::container(row)
            .width(Length::Fill)
            .padding([0, 8])
            .center_y(64)
            .style(move |theme: &Theme| widget::container::Style {
                background: Some(
                    if bar.scrolled {
                        theme.colors.surface_container
                    } else {
                        theme.colors.surface
                    }
                    .into(),
                ),
                text_color: Some(theme.colors.on_surface_variant),
                ..Default::default()
            })
            .into()
    }
}

impl<'a, Message: Clone + 'a> From<Search<'a, Message>> for Element<'a, Message> {
    fn from(search: Search<'a, Message>) -> Self {
        let input_id = widget::Id::unique();
        let empty = search.value.is_empty();
        let label = if empty {
            search.placeholder.clone()
        } else {
            search.value.clone()
        };
        let app_bar = search.app_bar_scrolled;
        let contained = search
            .recipe
            .map_or(app_bar.is_some(), |r| r == Recipe::Expressive);
        let label = if contained {
            let style = search.typography.style(TypeScale::BodyLarge);
            Element::new(
                crate::app_bar::title::Title::new(label, style.size, style.line_height, false)
                    .font(style.font),
            )
        } else {
            search
                .typography
                .text(label, TypeScale::BodyLarge)
                .width(Length::Fill)
                .wrapping(widget::text::Wrapping::None)
                .into()
        };
        let mut content = widget::row![Element::new(Glyph::Search), label]
            .spacing(if contained { 12 } else { 16 })
            .align_y(Alignment::Center);
        let has_actions = !search.trailing.is_empty();
        if has_actions {
            content = content
                .push(widget::Row::with_children(search.trailing).align_y(Alignment::Center));
        }
        let bar = Button::new(content)
            .height(56)
            .padding(
                iced::Padding::ZERO
                    .left(16)
                    .right(if has_actions { 4 } else { 16 }),
            )
            .width(Length::Fill)
            .shape_role(crate::ShapeScale::ExtraLarge)
            .palette(move |t| {
                (
                    match app_bar {
                        Some(true) => t.colors.surface_container_highest,
                        Some(false) => t.colors.surface_container,
                        None => t.colors.surface_container_high,
                    },
                    if empty {
                        t.colors.on_surface_variant
                    } else {
                        t.colors.on_surface
                    },
                )
            })
            .on_press_maybe(search.on_open);
        let bar = if has_actions {
            bar.interactive_children(false)
        } else {
            bar
        };
        let action = |glyph| {
            Button::new(Element::new(glyph))
                .variant(ButtonVariant::Text)
                .width(40)
                .height(40)
                .padding(8)
                .target_size(if contained {
                    crate::TargetSize::Touch
                } else {
                    crate::TargetSize::Compact
                })
                .palette(|t| (Color::TRANSPARENT, t.colors.on_surface))
        };
        let mut input = widget::text_input(&search.placeholder, &search.value)
            .id(input_id.clone())
            .font(search.typography.style(TypeScale::BodyLarge).font)
            .size(search.typography.style(TypeScale::BodyLarge).size)
            .line_height(widget::text::LineHeight::Absolute(
                search
                    .typography
                    .style(TypeScale::BodyLarge)
                    .line_height
                    .into(),
            ))
            .padding([8, 0])
            .width(Length::Fill)
            .on_submit_maybe(search.on_submit)
            .style(|t: &Theme, _| widget::text_input::Style {
                background: Color::TRANSPARENT.into(),
                border: Border::default(),
                icon: t.colors.on_surface_variant,
                placeholder: t.colors.on_surface_variant,
                value: t.colors.on_surface,
                selection: t.colors.secondary_container,
            });
        if let Some(callback) = search.on_input.clone() {
            input = input.on_input(move |value| callback(value));
        }
        let mut header = widget::row![
            action(Glyph::Back).on_press_maybe(search.on_close.clone()),
            input
        ]
        .spacing(if contained { 4 } else { 8 })
        .align_y(Alignment::Center)
        .height(56)
        .padding([0, if contained { 4 } else { 8 }]);
        // A stable trailing slot preserves the input's tree and width while clearing.
        header = header.push(if empty {
            widget::space()
                .width(if contained { 48 } else { 40 })
                .height(40)
                .into()
        } else {
            crate::staged::part(
                action(Glyph::Close).on_press_with_maybe(
                    search
                        .on_input
                        .map(|callback| move || callback(String::new())),
                ),
                crate::staged::Part::SearchClear,
            )
        });
        let full_header = Rc::new(Cell::new(search.full_screen.unwrap_or(false)));
        let panel = if contained {
            let field = widget::container(header)
                .width(Length::Fill)
                .style(|t: &Theme| widget::container::Style {
                    background: Some(t.colors.surface_container_highest.into()),
                    border: Border {
                        radius: t.shapes.corners(crate::ShapeScale::Full),
                        ..Default::default()
                    },
                    ..Default::default()
                });
            widget::column![
                widget::container(field)
                    .padding([12, 12])
                    .width(Length::Fill)
            ]
        } else {
            widget::column![
                crate::staged::header(header, full_header.clone()),
                crate::staged::part(crate::divider(), crate::staged::Part::SearchResults),
            ]
        };
        let panel = panel
            .push(
                widget::container(
                    widget::scrollable(
                        widget::container(crate::staged::part(
                            search.results,
                            crate::staged::Part::SearchResults,
                        ))
                        .width(Length::Fill)
                        .padding([0, 8]),
                    )
                    .direction(widget::scrollable::Direction::Vertical(
                        widget::scrollable::Scrollbar::new()
                            .width(4)
                            .scroller_width(4)
                            .spacing(4),
                    ))
                    .width(Length::Fill)
                    .height(Length::Fill),
                )
                .padding(if contained { [4, 8] } else { [16, 8] })
                .width(Length::Fill)
                .height(Length::Fill),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .into();
        let field = Element::new(SearchWidget {
            contained,
            in_app_bar: app_bar.is_some(),
            bar: bar.into(),
            panel,
            input_id,
            open: search.open,
            close: search.on_close,
            width: search.width,
            height: search.height,
            full_screen: search.full_screen,
            full_header,
        });
        if contained && app_bar.is_none() {
            widget::container(field).padding([0, 24]).into()
        } else {
            field
        }
    }
}
struct SearchWidget<'a, Message> {
    contained: bool,
    in_app_bar: bool,
    full_header: Rc<Cell<bool>>,
    bar: Element<'a, Message>,
    panel: Element<'a, Message>,
    input_id: widget::Id,
    open: bool,
    close: Option<Message>,
    width: Length,
    height: f32,
    full_screen: Option<bool>,
}
struct State {
    inactive: bool,
    bounds: Rectangle,
    shadow: crate::elevation::Cache,
    progress: Transition,
    was_open: bool,
    cancel_press: bool,
    focus_pending: bool,
    unfocus_pending: bool,
    outside_pressed: bool,
    motion: Cell<tokens::Motion>,
}
impl State {
    fn present(&self, open: bool) -> bool {
        open || self.progress.value > 0.0
    }
}
impl<Message: Clone> Widget<Message, Theme, Renderer> for SearchWidget<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }
    fn state(&self) -> tree::State {
        tree::State::new(State {
            inactive: false,
            bounds: Rectangle::default(),
            shadow: Default::default(),
            progress: Transition::standard(f32::from(self.open)),
            was_open: self.open,
            cancel_press: false,
            focus_pending: self.open,
            unfocus_pending: false,
            outside_pressed: false,
            motion: Cell::new(tokens::Motion::default()),
        })
    }
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.bar), Tree::new(&self.panel)]
    }
    fn diff(&self, tree: &mut Tree) {
        tree.children[0].diff(&self.bar);
        tree.children[1].diff(&self.panel);
        let state = tree.state.downcast_mut::<State>();
        if state.was_open != self.open {
            state.was_open = self.open;
            state.cancel_press |= self.open;
            state.focus_pending = self.open;
            state.unfocus_pending = !self.open;
            state.outside_pressed = false;
        }
    }
    fn size(&self) -> Size<Length> {
        Size::new(self.width, Length::Fixed(56.0))
    }
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let cap = if self.in_app_bar && self.width == Length::Fill {
            (limits.max().width / 2.).clamp(312., 720.)
        } else if self.contained && self.width == Length::Fill {
            // Reserve both 24px margins within the maximum docked width.
            720. - 2. * 24.
        } else {
            720.
        };
        let size = limits
            .max_width(cap)
            .resolve(self.width, 56.0, Size::new(360.0, 56.0));
        self.bar.as_widget_mut().layout(
            &mut tree.children[0],
            renderer,
            &layout::Limits::new(size, size),
        )
    }
    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if !tree.state.downcast_ref::<State>().present(self.open) {
            self.bar
                .as_widget_mut()
                .operate(&mut tree.children[0], layout, renderer, operation);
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
        if std::mem::take(&mut state.cancel_press) {
            // Programmatic opening can interrupt a press in a trailing action.
            crate::activity::update_covered(
                &mut self.bar,
                &mut tree.children[0],
                &Event::Window(window::Event::Unfocused),
                layout,
                renderer,
                clipboard,
                shell,
                viewport,
                !state.inactive,
            );
        }
        let now = match event {
            Event::Window(window::Event::RedrawRequested(now)) => *now,
            _ => crate::motion::now(),
        };
        let before = state.progress.value;
        let motion = state.motion.get();
        let changed = state.progress.set_motion(
            f32::from(self.open),
            now,
            if self.open {
                motion.search_enter
            } else {
                motion.search_exit
            },
            motion.spatial(crate::MotionSpeed::Slow),
        );
        if state.progress.tick(now) || changed {
            shell.request_redraw();
        }
        if before != state.progress.value {
            shell.invalidate_layout();
        }
        if !state.present(self.open) {
            self.bar.as_widget_mut().update(
                &mut tree.children[0],
                event,
                layout,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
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
        let state = tree.state.downcast_ref::<State>();
        state.motion.set(theme.effective_motion());
        self.bar.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            if state.present(self.open) {
                mouse::Cursor::Unavailable
            } else {
                cursor
            },
            viewport,
        );
    }
    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        if tree.state.downcast_ref::<State>().present(self.open) {
            mouse::Interaction::None
        } else {
            self.bar.as_widget().mouse_interaction(
                &tree.children[0],
                layout,
                cursor,
                viewport,
                renderer,
            )
        }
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
        if !state.present(self.open) {
            return self.bar.as_widget_mut().overlay(
                &mut tree.children[0],
                layout,
                renderer,
                viewport,
                translation,
            );
        }
        Some(overlay::Element::new(Box::new(SearchOverlay {
            contained: self.contained,
            panel: &mut self.panel,
            tree: &mut tree.children[1],
            state,
            input_id: &self.input_id,
            anchor: layout.bounds() + translation,
            open: self.open,
            close: &self.close,
            height: self.height,
            full_screen: self.full_screen,
            full_header: &self.full_header,
        })))
    }
}
struct SearchOverlay<'a, 'b, Message> {
    contained: bool,
    full_header: &'a Cell<bool>,
    panel: &'a mut Element<'b, Message>,
    tree: &'a mut Tree,
    state: &'a mut State,
    input_id: &'a widget::Id,
    anchor: Rectangle,
    open: bool,
    close: &'a Option<Message>,
    height: f32,
    full_screen: Option<bool>,
}
impl<Message: Clone> Overlay<Message, Theme, Renderer> for SearchOverlay<'_, '_, Message> {
    fn layout(&mut self, renderer: &Renderer, bounds: Size) -> layout::Node {
        let target = view_bounds(
            self.anchor,
            bounds,
            self.height,
            self.full_screen,
            self.contained,
        );
        self.full_header
            .set(self.full_screen.unwrap_or(bounds.width < 600.));
        let p = self.state.progress.value.clamp(0.0, 1.0);
        let area = Rectangle {
            x: self.anchor.x + (target.x - self.anchor.x) * p,
            y: self.anchor.y + (target.y - self.anchor.y) * p,
            width: self.anchor.width + (target.width - self.anchor.width) * p,
            height: self.anchor.height + (target.height - self.anchor.height) * p,
        };
        self.state.bounds = area;
        let node = self
            .panel
            .as_widget_mut()
            .layout(
                self.tree,
                renderer,
                &layout::Limits::new(target.size(), target.size()),
            )
            .move_to(area.position());
        if self.state.unfocus_pending {
            self.state.unfocus_pending = false;
            self.panel.as_widget_mut().operate(
                self.tree,
                Layout::new(&node),
                renderer,
                &mut iced::advanced::widget::operation::focusable::unfocus::<()>(),
            );
        }
        if self.state.focus_pending {
            self.state.focus_pending = false;
            self.panel.as_widget_mut().operate(
                self.tree,
                Layout::new(&node),
                renderer,
                &mut iced::advanced::widget::operation::focusable::focus::<()>(
                    self.input_id.clone(),
                ),
            );
        }
        layout::Node::with_children(bounds, vec![node])
    }
    fn operate(&mut self, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        if self.open {
            self.panel
                .as_widget_mut()
                .operate(self.tree, layout.child(0), renderer, operation);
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
        let motion = self.state.motion.get();
        let _phase = crate::staged::enter(crate::staged::Phase {
            kind: crate::staged::Kind::Search,
            open: self.open,
            initial: self.state.progress.value,
            base: 1.,
            enter: motion.search_enter,
            exit: motion.search_exit,
            above: false,
        });
        if !self.open {
            crate::activity::update_covered(
                self.panel,
                self.tree,
                event,
                layout.child(0),
                renderer,
                clipboard,
                shell,
                &layout.bounds(),
                !self.state.inactive,
            );
            if !matches!(event, Event::Window(_)) {
                shell.capture_event();
            }
            return;
        }
        if crate::focus::tab(
            self.panel,
            self.tree,
            layout.child(0),
            renderer,
            event,
            shell,
        ) {
            return;
        }
        if matches!(event, Event::Mouse(mouse::Event::ButtonPressed(_))) {
            crate::focus::clear(self.panel, self.tree, layout.child(0), renderer);
        }
        let outside = cursor.position().is_some() && !cursor.is_over(self.state.bounds);
        let mut dismiss = matches!(
            event,
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(keyboard::key::Named::Escape),
                ..
            })
        );
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                self.state.outside_pressed = outside
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                dismiss |= self.state.outside_pressed && outside;
                self.state.outside_pressed = false;
            }
            Event::Window(window::Event::Unfocused) | Event::Mouse(mouse::Event::CursorLeft) => {
                self.state.outside_pressed = false
            }
            _ => {}
        }
        if dismiss {
            if self.open
                && let Some(message) = self.close
            {
                shell.publish(message.clone());
            }
        } else if self.open {
            self.panel.as_widget_mut().update(
                self.tree,
                event,
                layout.child(0),
                cursor,
                renderer,
                clipboard,
                shell,
                &self.state.bounds,
            );
        }
        if !matches!(event, Event::Window(_)) {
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
        let panel = layout.child(0);
        let bounds = self.state.bounds;
        let full = self.full_screen.unwrap_or(layout.bounds().width < 600.0);
        let radius = if full {
            theme.shapes.radius(crate::ShapeScale::ExtraLarge)
                * (1.0 - self.state.progress.value.clamp(0.0, 1.0))
        } else {
            theme.shapes.radius(crate::ShapeScale::ExtraLarge)
        };
        if self.contained && !full {
            renderer.fill_quad(
                renderer::Quad {
                    bounds: layout.bounds(),
                    ..Default::default()
                },
                crate::theme::alpha(
                    theme.colors.scrim,
                    0.32 * self.state.progress.value.clamp(0., 1.),
                ),
            );
        }
        crate::elevation::draw_resizing(
            renderer,
            theme,
            bounds,
            panel.bounds().height,
            radius,
            if full { 0.0 } else { 3.0 },
            layout.bounds(),
            &self.state.shadow,
        );
        // A separate surface layer covers background text and SVG primitives on both renderers.
        renderer.with_layer(layout.bounds(), |renderer| {
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border: Border {
                        radius: radius.into(),
                        ..Default::default()
                    },
                    ..Default::default()
                },
                if self.contained {
                    if full {
                        theme.colors.surface
                    } else {
                        theme.colors.surface_container
                    }
                } else {
                    theme.colors.surface_container_high
                },
            )
        });
        let Some(clip) = bounds.intersection(&layout.bounds()) else {
            return;
        };
        renderer.with_layer(clip, |renderer| {
            self.panel.as_widget().draw(
                self.tree,
                renderer,
                theme,
                &renderer::Style {
                    text_color: theme.colors.on_surface,
                },
                panel,
                if self.open {
                    cursor
                } else {
                    mouse::Cursor::Unavailable
                },
                &clip,
            )
        });
    }
    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        if self.open {
            self.panel.as_widget().mouse_interaction(
                self.tree,
                layout.child(0),
                cursor,
                &self.state.bounds,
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
        if self.open {
            self.panel.as_widget_mut().overlay(
                self.tree,
                layout.child(0),
                renderer,
                &self.state.bounds,
                Vector::ZERO,
            )
        } else {
            None
        }
    }
}
fn view_bounds(
    anchor: Rectangle,
    window: Size,
    height: f32,
    full: Option<bool>,
    contained: bool,
) -> Rectangle {
    if full.unwrap_or(window.width < 600.0) {
        return Rectangle::new(Point::ORIGIN, window);
    }
    let margin = 8.0_f32.min(window.width / 4.0).min(window.height / 4.0);
    // The focused field has 12px margins *inside* its panel. Extend the
    // panel to the edge of the original 24px margins when there is space.
    let (width, x_margin) = if contained {
        ((anchor.width + 48.).clamp(360., 720.), 0.)
    } else {
        (anchor.width.max(360.), margin)
    };
    let width = width.min((window.width - 2. * x_margin).max(0.));
    let height = if contained {
        height.max(240.).min(window.height * 2. / 3.)
    } else {
        height
    }
    .min((window.height - 2. * margin).max(0.));
    Rectangle {
        x: (anchor.x
            - if contained {
                (width - anchor.width) / 2.
            } else {
                0.
            })
        .clamp(x_margin, (window.width - x_margin - width).max(x_margin)),
        y: anchor
            .y
            .clamp(margin, (window.height - margin - height).max(margin)),
        width,
        height,
    }
}
