//! Filled and outlined fields backed by iced's native single and multiline editors.
mod area;
mod suggestions;
use crate::{
    Element, Theme,
    motion::Transition,
    theme::alpha,
    tokens::{self, Motion},
};
pub use area::{TextArea, text_area};
use iced::advanced::{
    Clipboard, Layout, Shell, Widget, layout, overlay, renderer,
    text::{self, Renderer as _},
    widget::{Operation, Tree, tree},
};
use iced::{
    Border, Color, Event, Length, Point, Rectangle, Renderer, Size, Vector, keyboard, mouse, touch,
    widget::{self, text_input},
    window,
};
use std::cell::Cell;
use unicode_segmentation::UnicodeSegmentation;

type Paragraph = <Renderer as text::Renderer>::Paragraph;
type InputState = text_input::State<Paragraph>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextFieldVariant {
    #[default]
    Outlined,
    Filled,
}
/// A Material text field. Without an input callback, opt into read-only
/// selection or leave the control disabled.
/// See the [visual examples and variants](crate::guide::components::text_field).
pub struct TextField<'a, Message> {
    input: text_input::TextInput<'a, Message, Theme>,
    area: Option<Box<area::Area<'a, Message>>>,
    suggestions: Option<Box<suggestions::Suggestions<'a, Message>>>,
    recipe: crate::Recipe,
    read_only: bool,
    secure: bool,
    clear_button: bool,
    counter: Option<(usize, usize)>,
    label: String,
    populated: bool,
    supporting: Option<String>,
    error: bool,
    enabled: bool,
    disabled: bool,
    on_input: Option<std::rc::Rc<dyn Fn(String) -> Message + 'a>>,
    width: Length,
    background: Option<Box<dyn Fn(&Theme) -> Color + 'a>>,
    font: Option<iced::Font>,
    typography: crate::Typography,
    variant: TextFieldVariant,
    leading: Element<'a, Message>,
    has_leading: bool,
    trailing: Trailing<'a, Message>,
    prefix: String,
    suffix: String,
    activate: Option<Message>,
    selection_only: bool,
    value: String,
}
enum AutomaticSlot {
    Empty,
    Clear,
    Error,
}
enum Trailing<'a, Message> {
    Passive(Element<'a, Message>),
    Automatic(Element<'a, Message>, AutomaticSlot),
    Action(Box<crate::Button<'a, Message>>, Message),
}
impl<'a, Message: Clone + 'a> Trailing<'a, Message> {
    fn widget(&self) -> &dyn Widget<Message, Theme, Renderer> {
        match self {
            Self::Passive(e) | Self::Automatic(e, ..) => e.as_widget(),
            Self::Action(b, _) => b.as_ref(),
        }
    }
    fn widget_mut(&mut self) -> &mut dyn Widget<Message, Theme, Renderer> {
        match self {
            Self::Passive(e) | Self::Automatic(e, ..) => e.as_widget_mut(),
            Self::Action(b, _) => b.as_mut(),
        }
    }
    fn present(&self) -> bool {
        !matches!(self, Self::Automatic(_, AutomaticSlot::Empty))
    }
    fn interactive(&self) -> bool {
        matches!(
            self,
            Self::Action(..) | Self::Automatic(_, AutomaticSlot::Clear)
        )
    }
    fn sync(self, enabled: bool, recipe: crate::Recipe) -> Self {
        match self {
            Self::Action(b, message) => Self::Action(
                Box::new(
                    (*b).target_size(if recipe == crate::Recipe::Expressive {
                        crate::TargetSize::Touch
                    } else {
                        crate::TargetSize::Compact
                    })
                    .on_press_maybe(enabled.then_some(message.clone())),
                ),
                message,
            ),
            passive => passive,
        }
    }
}
/// See the [component showcase](crate::guide::components::text_field) for variants and motion.
#[cfg_attr(iced_m3_doc_media, doc = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/generated/text_field-primary.md")))]
pub fn text_field<'a, Message: Clone + 'a>(label: &str, value: &str) -> TextField<'a, Message> {
    TextField::new(label, value)
}
impl<'a, Message: Clone + 'a> TextField<'a, Message> {
    pub(crate) fn with_typography(mut self, typography: crate::Typography) -> Self {
        let style = typography.style(crate::TypeScale::BodyLarge);
        self.input = self
            .input
            .font(style.font)
            .size(style.size)
            .line_height(text::LineHeight::Absolute(style.line_height.into()));
        self.typography = typography;
        self
    }
    fn body_style(&self) -> crate::TypeStyle {
        self.typography.style(crate::TypeScale::BodyLarge)
    }
    fn supporting_style(&self) -> crate::TypeStyle {
        self.typography.style(crate::TypeScale::BodySmall)
    }
    pub(crate) fn field_height(&self) -> f32 {
        (self.body_style().line_height
            + if self.internal_label() {
                self.supporting_style().line_height + 16.0
            } else {
                32.0
            })
        .max(tokens::size::FIELD)
    }
    pub(crate) fn inset(&self) -> f32 {
        if self.expressive() {
            0.
        } else {
            self.supporting_style().line_height / 2.
        }
    }
    fn expressive(&self) -> bool {
        self.recipe == crate::Recipe::Expressive
    }
    fn internal_label(&self) -> bool {
        self.expressive() || self.variant == TextFieldVariant::Filled
    }
    fn invalid(&self) -> bool {
        self.error || self.counter.is_some_and(|(used, limit)| used > limit)
    }
    fn input_padding(&self, left: f32, right: f32) -> iced::Padding {
        let internal = self.internal_label();
        iced::Padding {
            left: 16. + left,
            right: 16. + right,
            top: if internal {
                self.supporting_style().line_height + 8.
            } else {
                16.
            },
            bottom: if internal { 8. } else { 16. },
        }
    }
    fn slot_width(&self) -> f32 {
        if self.expressive() { 40. } else { 36. }
    }
    fn native(&self) -> &dyn Widget<Message, Theme, Renderer> {
        if let Some(area) = &self.area {
            area.editor.as_widget()
        } else {
            &self.input
        }
    }
    fn native_mut(&mut self) -> &mut dyn Widget<Message, Theme, Renderer> {
        if let Some(area) = &mut self.area {
            area.editor.as_widget_mut()
        } else {
            &mut self.input
        }
    }
    fn focused(&self, tree: &Tree) -> bool {
        if self.selection_only {
            tree.state.downcast_ref::<State>().focus.focused
        } else if self.area.is_some() {
            tree.children[0]
                .state
                .downcast_ref::<area::EditorState>()
                .is_focused()
        } else {
            tree.children[0]
                .state
                .downcast_ref::<InputState>()
                .is_focused()
        }
    }
    /// Full-height internal label, rounded container and no filled underline
    /// with [`Recipe::Expressive`](crate::Recipe::Expressive).
    pub fn recipe(mut self, recipe: crate::Recipe) -> Self {
        self.recipe = recipe;
        self.refresh_trailing()
    }
    /// Allow native selection and copy without accepting edits or submissions.
    /// A read-only value is focusable even without an input callback.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self.sync_enabled()
    }
    /// Show a soft limit measured in Unicode grapheme clusters. Overflow uses
    /// error styling but never truncates the application-owned value.
    pub fn character_counter(mut self, limit: usize) -> Self {
        self.counter = Some((self.value.graphemes(true).count(), limit));
        self.refresh_trailing()
    }
    /// Offer matching values while editing. Selecting one uses the regular
    /// input callback. Filtering is a case-insensitive substring match.
    /// Read-only, disabled and secure fields never open suggestions.
    pub fn suggestions(mut self, values: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.suggestions = Some(Box::new(suggestions::Suggestions::new(values, &self.value)));
        self
    }
    /// Show the automatic clear action on populated editable Expressive
    /// fields. An explicit trailing slot takes precedence.
    pub fn clear_button(mut self, show: bool) -> Self {
        self.clear_button = show;
        self.refresh_trailing()
    }
    fn refresh_trailing(mut self) -> Self {
        if matches!(self.trailing, Trailing::Automatic(..)) {
            self.trailing = if self.expressive() && self.invalid() {
                Trailing::Automatic(
                    Element::new(crate::glyph::Glyph::Error),
                    AutomaticSlot::Error,
                )
            } else if self.expressive()
                && self.clear_button
                && self.enabled
                && self.populated
                && !self.read_only
                && let Some(handler) = self.on_input.clone()
            {
                let button = crate::icon_button(Element::new(crate::glyph::Glyph::Clear))
                    .target_size(crate::TargetSize::Touch)
                    .on_press_with_maybe(Some(move || handler(String::new())));
                Trailing::Automatic(button.into(), AutomaticSlot::Clear)
            } else if matches!(self.trailing, Trailing::Automatic(_, AutomaticSlot::Empty)) {
                return self;
            } else {
                Trailing::Automatic(widget::space().into(), AutomaticSlot::Empty)
            };
        } else {
            self.trailing = self.trailing.sync(self.enabled, self.recipe);
        }
        self
    }
    pub fn new(label: &str, value: &str) -> Self {
        crate::fonts::ensure_loaded();
        Self {
            input: text_input::TextInput::new("", value)
                .font(crate::fonts::REGULAR)
                .size(tokens::TypeScale::Body.metrics().0)
                .line_height(text::LineHeight::Absolute(24.0.into()))
                .padding([16.0, 16.0])
                .style(|theme: &Theme, _| input_style(theme, false)),
            area: None,
            suggestions: None,
            read_only: false,
            secure: false,
            clear_button: true,
            counter: None,
            recipe: crate::Recipe::Baseline,
            label: label.into(),
            populated: !value.is_empty(),
            supporting: None,
            error: false,
            enabled: false,
            disabled: false,
            on_input: None,
            width: Length::Fill,
            background: None,
            font: None,
            typography: crate::Typography::default(),
            variant: TextFieldVariant::Outlined,
            leading: widget::space().into(),
            has_leading: false,
            trailing: Trailing::Automatic(widget::space().into(), AutomaticSlot::Empty),
            prefix: String::new(),
            suffix: String::new(),
            activate: None,
            selection_only: false,
            value: value.into(),
        }
    }
    /// Passive 24px icon slot, inset 12px for baseline or 16px for Expressive.
    pub fn leading(mut self, icon: impl Into<Element<'a, Message>>) -> Self {
        self.leading = widget::container(icon).center_x(24).center_y(24).into();
        self.has_leading = true;
        self
    }
    /// Passive trailing icon. Use `trailing_action` for a keyboard-reachable action.
    pub fn trailing(mut self, icon: impl Into<Element<'a, Message>>) -> Self {
        self.trailing = Trailing::Passive(widget::container(icon).center_x(24).center_y(24).into());
        self
    }
    /// A trailing icon button, disabled together with its field. Its target
    /// is 40px in the baseline layout and 48px in the Expressive layout.
    pub fn trailing_action(
        mut self,
        icon: impl Into<Element<'a, Message>>,
        message: Message,
    ) -> Self {
        self.trailing = Trailing::Action(Box::new(crate::icon_button(icon)), message)
            .sync(self.enabled, self.recipe);
        self
    }
    /// Display an affix without adding it to the editable value or clipboard.
    pub fn prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = prefix.into();
        self
    }
    /// Display a unit or other suffix outside the editable value.
    pub fn suffix(mut self, suffix: impl Into<String>) -> Self {
        self.suffix = suffix.into();
        self
    }
    // A selection-only field shares the exact field drawing recipe, but owns a
    // focus target instead of focusing the native text editor or starting an IME.
    pub(crate) fn on_activate(mut self, message: Option<Message>) -> Self {
        self.selection_only = true;
        self.activate = message;
        self.sync_enabled()
    }
    pub fn variant(mut self, variant: TextFieldVariant) -> Self {
        self.variant = variant;
        self
    }
    pub fn on_input(mut self, handler: impl Fn(String) -> Message + 'a) -> Self {
        self.on_input = Some(std::rc::Rc::new(handler));
        self.sync_enabled()
    }
    pub fn on_submit(mut self, message: Message) -> Self {
        self.input = self.input.on_submit(message);
        self
    }
    pub fn on_paste(mut self, handler: impl Fn(String) -> Message + 'a) -> Self {
        self.input = self.input.on_paste(handler);
        self
    }
    pub fn id(mut self, id: impl Into<iced::widget::Id>) -> Self {
        self.input = self.input.id(id);
        self
    }
    pub fn secure(mut self, secure: bool) -> Self {
        self.secure = secure;
        self.input = self.input.secure(secure);
        self
    }
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }
    /// Set the same typeface for the value, floating label, and supporting text.
    pub fn font(mut self, font: iced::Font) -> Self {
        self.input = self.input.font(font);
        self.font = Some(font);
        self
    }
    pub fn supporting_text(mut self, text: impl Into<String>) -> Self {
        self.supporting = Some(text.into());
        self
    }
    /// Error text replaces supporting text and changes outline and label roles.
    pub fn error(mut self, text: impl Into<String>) -> Self {
        self.supporting = Some(text.into());
        self.error = true;
        self.refresh_trailing()
    }
    /// Disable editing and trailing actions without discarding callbacks.
    /// The override defaults to false and is independent of builder order.
    /// Clearing it restores read-only selection or editing with an input callback.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self.sync_enabled()
    }
    fn sync_enabled(mut self) -> Self {
        self.enabled = !self.disabled
            && (self.read_only || self.on_input.is_some() || self.activate.is_some());
        let handler = self
            .on_input
            .as_ref()
            .filter(|_| !self.disabled && !self.read_only)
            .cloned();
        // Native status is always Disabled without an edit callback. Read-only
        // and select triggers still display a normal foreground when enabled.
        let enabled = self.enabled;
        self.input = self
            .input
            .on_input_maybe(handler.map(|handler| move |text| handler(text)))
            .style(move |theme: &Theme, _| input_style(theme, enabled));
        self.refresh_trailing()
    }
    /// Set an explicit field fill. Outlined fields are transparent by default.
    /// The baseline floating label uses a real gap in the border.
    pub fn background(mut self, color: Color) -> Self {
        self.background = Some(Box::new(move |_| color));
        self
    }
    /// Resolve an explicit field fill from the theme. This does not paint outside
    /// the field behind its floating label.
    pub fn background_with(mut self, color: impl Fn(&Theme) -> Color + 'a) -> Self {
        self.background = Some(Box::new(color));
        self
    }
}

fn input_style(theme: &Theme, enabled: bool) -> text_input::Style {
    let c = theme.colors;
    text_input::Style {
        background: Color::TRANSPARENT.into(),
        border: Border::default(),
        icon: c.on_surface_variant,
        placeholder: c.on_surface_variant,
        value: if enabled {
            c.on_surface
        } else {
            alpha(c.on_surface, 0.38)
        },
        selection: c.primary_container,
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Pointer {
    Mouse,
    Touch(touch::Finger),
}

struct State {
    suggestions: Option<Box<suggestions::State>>,
    counter: text::paragraph::Plain<Paragraph>,
    counter_width: f32,
    floating: Transition,
    hover: Transition,
    motion: Cell<Motion>,
    label: text::paragraph::Plain<Paragraph>,
    supporting: text::paragraph::Plain<Paragraph>,
    prefix: text::paragraph::Plain<Paragraph>,
    suffix: text::paragraph::Plain<Paragraph>,
    prefix_width: f32,
    suffix_width: f32,
    focus: crate::focus::Focus,
    pressed: Option<Pointer>,
    automatic_clear: bool,
}
impl<'a, Message: Clone + 'a> Widget<Message, Theme, Renderer> for TextField<'a, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }
    fn state(&self) -> tree::State {
        tree::State::new(State {
            suggestions: None,
            counter: Default::default(),
            counter_width: 0.,
            floating: Transition::new(if self.populated || (self.expressive() && self.invalid()) {
                1.0
            } else {
                0.0
            }),
            hover: Transition::new(0.0),
            motion: Cell::new(Motion::default()),
            label: Default::default(),
            supporting: Default::default(),
            prefix: Default::default(),
            suffix: Default::default(),
            prefix_width: 0.0,
            suffix_width: 0.0,
            focus: Default::default(),
            pressed: None,
            automatic_clear: matches!(self.trailing, Trailing::Automatic(_, AutomaticSlot::Clear)),
        })
    }
    fn children(&self) -> Vec<Tree> {
        vec![
            Tree::new(self.native()),
            Tree::new(self.leading.as_widget()),
            Tree::new(self.trailing.widget()),
        ]
    }
    fn diff(&self, tree: &mut Tree) {
        tree.children[0].diff(self.native());
        tree.children[1].diff(self.leading.as_widget());
        // Both actions are buttons. A press on Clear must never activate a
        // replacement trailing action, even though their widget tags match.
        let state = tree.state.downcast_mut::<State>();
        let clear = matches!(self.trailing, Trailing::Automatic(_, AutomaticSlot::Clear));
        if state.automatic_clear != clear {
            tree.children[2] = Tree::new(self.trailing.widget());
            state.automatic_clear = clear;
        } else {
            tree.children[2].diff(self.trailing.widget());
        }
        self.diff_suggestions(tree);
        if !self.enabled {
            let state = tree.state.downcast_mut::<State>();
            state.focus.focused = false;
            state.focus.key = None;
            state.pressed = None;
            if self.area.is_some() {
                tree.children[0] = Tree::new(self.native());
            } else {
                tree.children[0]
                    .state
                    .downcast_mut::<InputState>()
                    .unfocus();
            }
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
        let width = limits
            .resolve(self.width, Length::Shrink, Size::new(280.0, 0.0))
            .width;
        let state = tree.state.downcast_mut::<State>();
        let leading = if self.has_leading {
            self.slot_width()
        } else {
            0.0
        };
        let trailing = if self.trailing.present() {
            self.slot_width()
        } else {
            0.0
        };
        let available = (width - 32.0 - leading - trailing).max(0.0);
        for (text, paragraph) in [
            (&self.prefix, &mut state.prefix),
            (&self.suffix, &mut state.suffix),
        ] {
            paragraph.update(super::text_field::paragraph(
                text,
                available / 3.0,
                self.body_style().size,
                self.body_style().line_height,
                text::Wrapping::None,
                self.font.unwrap_or(self.body_style().font),
            ));
        }
        state.prefix_width = if self.prefix.is_empty() {
            0.0
        } else {
            state.prefix.min_width().min(available / 3.0) + 4.0
        };
        state.suffix_width = if self.suffix.is_empty() {
            0.0
        } else {
            state.suffix.min_width().min(available / 3.0) + 4.0
        };
        let padding =
            self.input_padding(leading + state.prefix_width, trailing + state.suffix_width);
        let body = self.body_style();
        let small = self.supporting_style();
        let label_size = body.size + (small.size - body.size) * state.floating.value;
        state.label.update(paragraph(
            &self.label,
            available,
            label_size,
            body.line_height + (small.line_height - body.line_height) * state.floating.value,
            text::Wrapping::None,
            self.font.unwrap_or(if state.floating.value < 0.5 {
                body.font
            } else {
                small.font
            }),
        ));
        let mut foot = small;
        let expressive = self.expressive();
        if expressive {
            foot.line_height = (small.line_height - 4.).max(small.size);
        }
        let inner_width = (width - 32.).max(0.);
        state.counter_width = 0.;
        if let Some((used, limit)) = self.counter {
            state.counter.update(paragraph(
                &format!("{used}/{limit}"),
                inner_width,
                foot.size,
                foot.line_height,
                text::Wrapping::None,
                self.font.unwrap_or(foot.font),
            ));
            state.counter_width = state.counter.min_width().min(inner_width);
        }
        let support_width = if self.counter.is_some() {
            (inner_width - state.counter_width - 16.).max(0.)
        } else {
            inner_width
        };
        state.supporting.update(paragraph(
            self.supporting.as_deref().unwrap_or(""),
            support_width,
            foot.size,
            foot.line_height,
            text::Wrapping::WordOrGlyph,
            self.font.unwrap_or(foot.font),
        ));
        let support = if self.supporting.is_some() || self.counter.is_some() {
            state.supporting.min_height().max(foot.line_height) + if expressive { 4. } else { 8. }
        } else {
            0.
        };
        let inset = self.inset();
        let input = if let Some(area) = &mut self.area {
            // TextEditor subtracts padding before shaping but adds it after
            // constraining its shrink height. Cap the final padded node too.
            let max = (area.max_lines as f32 * body.line_height)
                .min((limits.max().height - padding.y() - inset - support).max(body.line_height));
            let min = (area.min_lines as f32 * body.line_height).min(max);
            let limit = max + padding.y();
            let node = area.editor.as_widget_mut().layout(
                &mut tree.children[0],
                renderer,
                &layout::Limits::new(Size::new(0., min), Size::new(width, limit)),
            );
            layout::Node::new(Size::new(width, node.size().height.min(limit)))
        } else {
            let input = std::mem::replace(&mut self.input, text_input::TextInput::new("", ""));
            self.input = input.padding(padding);
            let limits = layout::Limits::new(Size::ZERO, Size::new(width, self.field_height()));
            Widget::layout(&mut self.input, &mut tree.children[0], renderer, &limits)
        }
        .move_to(Point::new(0., inset));
        let field_height = input.size().height;
        let leading_node = self
            .leading
            .as_widget_mut()
            .layout(
                &mut tree.children[1],
                renderer,
                &layout::Limits::new(Size::ZERO, Size::new(24.0, 24.0)),
            )
            .move_to(Point::new(
                if expressive { 16. } else { 12. },
                inset + (field_height - 24.0) / 2.0,
            ));
        let side = if self.trailing.interactive() {
            if expressive { 48.0 } else { 40.0 }
        } else {
            24.0
        };
        let trailing_node = self
            .trailing
            .widget_mut()
            .layout(
                &mut tree.children[2],
                renderer,
                &layout::Limits::new(Size::ZERO, Size::new(side, side)),
            )
            .move_to(Point::new(
                (width - 28.0 - side / 2.0).max(0.0),
                inset + (field_height - side) / 2.0,
            ));
        layout::Node::with_children(
            Size::new(width, inset + field_height + support),
            vec![input, leading_node, trailing_node],
        )
    }
    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if self.selection_only {
            let state = tree.state.downcast_mut::<State>();
            let id = state.focus.id.clone();
            if self.enabled {
                operation.focusable(Some(&id), layout.child(0).bounds(), &mut state.focus);
                operation.custom(Some(&id), layout.child(0).bounds(), &mut state.focus);
            }
            operation.text(None, layout.child(0).bounds(), &self.label);
            operation.text(None, layout.child(0).bounds(), &self.value);
        } else {
            // Native TextInput exposes focus operations even without on_input.
            // Disabled Material fields must not become Tab/ID focus targets.
            if self.enabled {
                self.native_mut().operate(
                    &mut tree.children[0],
                    layout.child(0),
                    renderer,
                    operation,
                );
            }
            if self.enabled && self.trailing.interactive() {
                self.trailing.widget_mut().operate(
                    &mut tree.children[2],
                    layout.child(2),
                    renderer,
                    operation,
                );
            }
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
        let over_slot = (self.has_leading && cursor.is_over(layout.child(1).bounds()))
            || (self.trailing.present() && cursor.is_over(layout.child(2).bounds()));
        if let Some(message) = &self.activate {
            let state = tree.state.downcast_mut::<State>();
            let over = cursor.is_over(layout.child(0).bounds()) && cursor.is_over(*viewport);
            let pointer = match event {
                Event::Touch(
                    touch::Event::FingerPressed { id, .. }
                    | touch::Event::FingerLifted { id, .. }
                    | touch::Event::FingerLost { id, .. },
                ) => Pointer::Touch(*id),
                _ => Pointer::Mouse,
            };
            match event {
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                | Event::Touch(touch::Event::FingerPressed { .. })
                    if state.pressed.is_none() =>
                {
                    state.pressed = over.then_some(pointer);
                    state.focus.focused = over;
                    state.focus.visible = false;
                    if over {
                        shell.capture_event();
                        shell.request_redraw();
                    }
                }
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                | Event::Touch(touch::Event::FingerLifted { .. })
                    if state.pressed == Some(pointer) =>
                {
                    state.pressed = None;
                    if over {
                        shell.publish(message.clone());
                    }
                    shell.capture_event();
                    shell.request_redraw();
                }
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key: keyboard::Key::Named(key),
                    repeat,
                    ..
                }) if state.focus.focused
                    && matches!(
                        key,
                        keyboard::key::Named::Enter | keyboard::key::Named::Space
                    ) =>
                {
                    if !repeat {
                        state.focus.key = Some(*key);
                    }
                    shell.capture_event();
                }
                Event::Keyboard(keyboard::Event::KeyReleased {
                    key: keyboard::Key::Named(key),
                    ..
                }) if state.focus.key == Some(*key) => {
                    state.focus.key = None;
                    if state.focus.focused {
                        shell.publish(message.clone());
                    }
                    shell.capture_event();
                    shell.request_redraw();
                }
                Event::Touch(touch::Event::FingerLost { .. }) if state.pressed == Some(pointer) => {
                    state.pressed = None;
                }
                Event::Window(window::Event::Unfocused)
                | Event::Mouse(mouse::Event::CursorLeft) => {
                    state.pressed = None;
                    state.focus.key = None;
                }
                _ => {}
            }
        } else {
            if self.trailing.interactive() {
                let mut actions = Vec::new();
                let mut local = Shell::new(&mut actions);
                self.trailing.widget_mut().update(
                    &mut tree.children[2],
                    event,
                    layout.child(2),
                    cursor,
                    renderer,
                    clipboard,
                    &mut local,
                    viewport,
                );
                if !local.is_empty()
                    && matches!(self.trailing, Trailing::Automatic(_, AutomaticSlot::Clear))
                {
                    tree.children[0].state.downcast_mut::<InputState>().focus();
                    shell.request_redraw();
                }
                shell.merge(local, std::convert::identity);
            }
            if (self.enabled || matches!(event, Event::Window(_)))
                && !(shell.is_event_captured()
                    || over_slot && matches!(event, Event::Mouse(mouse::Event::ButtonPressed(_))))
            {
                // Keep native text selection and copy. A read-only field must
                // not open an IME, blink a caret or submit an edit.
                let read_only_event = self.read_only
                    && matches!(
                        event,
                        Event::Window(window::Event::RedrawRequested(_))
                            | Event::InputMethod(
                                iced::advanced::input_method::Event::Opened
                                    | iced::advanced::input_method::Event::Preedit(..)
                                    | iced::advanced::input_method::Event::Commit(_)
                            )
                            | Event::Keyboard(keyboard::Event::KeyPressed {
                                key: keyboard::Key::Named(keyboard::key::Named::Enter),
                                ..
                            })
                    );
                if !read_only_event {
                    self.native_mut().update(
                        &mut tree.children[0],
                        event,
                        layout.child(0),
                        if over_slot {
                            mouse::Cursor::Unavailable
                        } else {
                            cursor
                        },
                        renderer,
                        clipboard,
                        shell,
                        viewport,
                    );
                }
            }
        }
        let focused = self.focused(tree);
        self.update_suggestions(tree, event, layout, cursor, focused, shell);
        let state = tree.state.downcast_mut::<State>();
        let now = match event {
            Event::Window(window::Event::RedrawRequested(now)) => *now,
            _ => crate::motion::now(),
        };
        let field = layout.children().next().unwrap().bounds();
        let hovered = self.enabled && cursor.is_over(field) && cursor.is_over(*viewport);
        if state.hover.set_motion(
            f32::from(hovered),
            now,
            state.motion.get().short,
            state.motion.get().effects(crate::MotionSpeed::Fast),
        ) {
            shell.request_redraw();
        }
        if state.floating.set_motion(
            if focused || self.populated || (self.expressive() && self.invalid()) {
                1.0
            } else {
                0.0
            },
            now,
            state.motion.get().medium,
            state.motion.get().spatial(crate::MotionSpeed::Fast),
        ) {
            shell.request_redraw();
            shell.invalidate_layout();
        }
        if let Event::Window(window::Event::RedrawRequested(_)) = event {
            if state.hover.tick(now) {
                shell.request_redraw();
            }
            let before = state.floating.value;
            if state.floating.tick(now) {
                shell.request_redraw();
            }
            if before != state.floating.value {
                shell.invalidate_layout();
            }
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
        let bounds = layout.bounds();
        let Some(clip) = bounds.intersection(viewport) else {
            return;
        };
        let field = layout.child(0).bounds();
        let state = tree.state.downcast_ref::<State>();
        state.motion.set(theme.effective_motion());
        let focused = self.enabled && self.focused(tree);
        let expressive = self.expressive();
        let invalid = self.invalid();
        let c = theme.colors;
        let filled = self.variant == TextFieldVariant::Filled;
        let hovered = cursor.is_over(field) && cursor.is_over(*viewport);
        // Selects and read-only inputs lack an insertion caret. Keep a
        // visible keyboard focus cue for those controls in both variants.
        let focus_border = expressive
            && focused
            && (self.read_only || (self.selection_only && state.focus.visible));
        let outline = if expressive {
            if !self.enabled {
                alpha(c.on_surface, 0.12)
            } else if invalid {
                c.error
            } else if focus_border {
                c.primary
            } else {
                c.outline_variant
            }
        } else if !self.enabled {
            alpha(c.on_surface, if filled { 0.38 } else { 0.12 })
        } else if invalid && hovered && !focused {
            c.on_error_container
        } else if invalid {
            c.error
        } else if focused {
            c.primary
        } else if hovered {
            c.on_surface
        } else if filled {
            c.on_surface_variant
        } else {
            c.outline
        };
        let label_color = if !self.enabled {
            alpha(c.on_surface, 0.38)
        } else if expressive {
            if invalid {
                c.error
            } else {
                c.on_surface_variant
            }
        } else if focused || invalid || (hovered && !filled) {
            outline
        } else {
            c.on_surface_variant
        };
        let background = if filled && !self.enabled {
            alpha(c.on_surface, 0.04)
        } else {
            self.background
                .as_ref()
                .map(|color| color(theme))
                .unwrap_or(if expressive && filled {
                    if invalid {
                        c.error_container
                    } else {
                        c.surface_container
                    }
                } else if filled {
                    c.surface_container_highest
                } else {
                    Color::TRANSPARENT
                })
        };
        let progress = state.floating.value;
        let leading = if self.has_leading {
            self.slot_width()
        } else {
            0.0
        };
        let label_x = field.x
            + 16.0
            + leading
                * if self.internal_label() {
                    1.0
                } else {
                    1.0 - progress
                };
        let body = self.body_style();
        let small = self.supporting_style();
        let label_height = body.line_height + (small.line_height - body.line_height) * progress;
        let rest_y = (self.field_height() - body.line_height) / 2.0;
        let float_y = if self.internal_label() {
            8.0
        } else {
            -self.inset()
        };
        let label_y = field.y + rest_y + (float_y - rest_y) * progress;
        let corner = theme
            .shapes
            .radius(if expressive {
                crate::ShapeScale::Large
            } else {
                crate::ShapeScale::ExtraSmall
            })
            .min(field.height / 2.0)
            .min(field.width / 2.0);
        let label_width = state.label.min_width().min((field.width - 32.0).max(0.0));
        renderer.with_layer(clip, |renderer| {
            renderer.fill_quad(
                renderer::Quad {
                    bounds: field,
                    border: Border {
                        color: outline,
                        width: 0.0,
                        radius: if filled && !expressive {
                            iced::border::Radius {
                                top_left: corner,
                                top_right: corner,
                                bottom_left: 0.0,
                                bottom_right: 0.0,
                            }
                        } else {
                            corner.into()
                        },
                    },
                    ..Default::default()
                },
                background,
            );
            if !filled || focus_border {
                let border = renderer::Quad {
                    bounds: field,
                    border: Border {
                        color: outline,
                        width: if focus_border || (focused && !expressive) {
                            tokens::size::FOCUS_OUTLINE
                        } else {
                            tokens::size::OUTLINE
                        },
                        radius: corner.into(),
                    },
                    ..Default::default()
                };
                // Clip the outline around the moving label instead of erasing
                // it with an assumed parent color. The fill remains independent.
                let notch_left = (label_x - 4.0).max(field.x + corner);
                let notch_right = (label_x + label_width + 4.0).min(field.x + field.width - corner);
                let notch = Rectangle {
                    x: notch_left,
                    y: label_y,
                    width: (notch_right - notch_left).max(0.0),
                    height: label_height,
                };
                if !expressive
                    && progress > 0.0
                    && notch.y < field.y + border.border.width
                    && let Some(gap) = notch.intersection(&clip)
                {
                    for piece in [
                        Rectangle {
                            height: gap.y - clip.y,
                            ..clip
                        },
                        Rectangle {
                            y: gap.y + gap.height,
                            height: clip.y + clip.height - gap.y - gap.height,
                            ..clip
                        },
                        Rectangle {
                            x: clip.x,
                            width: gap.x - clip.x,
                            ..gap
                        },
                        Rectangle {
                            x: gap.x + gap.width,
                            width: clip.x + clip.width - gap.x - gap.width,
                            ..gap
                        },
                    ] {
                        if piece.width > 0.0 && piece.height > 0.0 {
                            renderer.with_layer(piece, |renderer| {
                                renderer.fill_quad(border, Color::TRANSPARENT);
                            });
                        }
                    }
                } else {
                    renderer.fill_quad(border, Color::TRANSPARENT);
                }
            }
            if (filled || expressive) && self.enabled && state.hover.value > 0.0 {
                renderer.fill_quad(
                    renderer::Quad {
                        bounds: field,
                        border: Border {
                            radius: if expressive {
                                corner.into()
                            } else {
                                iced::border::Radius {
                                    top_left: corner,
                                    top_right: corner,
                                    bottom_left: 0.0,
                                    bottom_right: 0.0,
                                }
                            },
                            ..Default::default()
                        },
                        ..Default::default()
                    },
                    alpha(c.on_surface, tokens::state::HOVER * state.hover.value),
                );
            }
            if filled && !expressive {
                let height = if focused { 2.0 } else { 1.0 };
                renderer.fill_quad(
                    renderer::Quad {
                        bounds: Rectangle {
                            x: field.x,
                            y: field.y + field.height - height,
                            width: field.width,
                            height,
                        },
                        ..Default::default()
                    },
                    outline,
                );
            }
            Widget::draw(
                self.native(),
                &tree.children[0],
                renderer,
                theme,
                style,
                layout.children().next().unwrap(),
                cursor,
                &clip,
            );
            let adornment_style = renderer::Style {
                text_color: if self.enabled {
                    c.on_surface_variant
                } else {
                    alpha(c.on_surface, 0.38)
                },
            };
            self.leading.as_widget().draw(
                &tree.children[1],
                renderer,
                theme,
                &adornment_style,
                layout.child(1),
                cursor,
                &clip,
            );
            let trailing_style = if expressive && self.enabled && invalid {
                renderer::Style {
                    text_color: c.error,
                }
            } else {
                adornment_style
            };
            self.trailing.widget().draw(
                &tree.children[2],
                renderer,
                theme,
                &trailing_style,
                layout.child(2),
                cursor,
                &clip,
            );
            let trailing = if self.trailing.present() {
                self.slot_width()
            } else {
                0.0
            };
            let text_y = field.y
                + if self.internal_label() {
                    small.line_height + 8.0
                } else {
                    16.0
                };
            let affix_color = alpha(
                adornment_style.text_color,
                progress * adornment_style.text_color.a,
            );
            for (paragraph, x, width) in [
                (
                    &state.prefix,
                    field.x + 16.0 + leading,
                    state.prefix_width - 4.0,
                ),
                (
                    &state.suffix,
                    field.x + field.width - 16.0 - trailing - state.suffix_width + 4.0,
                    state.suffix_width - 4.0,
                ),
            ] {
                if width > 0.0
                    && let Some(affix_clip) = (Rectangle {
                        x,
                        y: text_y,
                        width,
                        height: body.line_height,
                    })
                    .intersection(&clip)
                {
                    renderer.fill_paragraph(
                        paragraph.raw(),
                        Point::new(x, text_y),
                        affix_color,
                        affix_clip,
                    );
                }
            }
            let label_clip = Rectangle {
                x: label_x,
                y: bounds.y,
                width: (field.x + field.width
                    - 16.0
                    - label_x
                    - if expressive { trailing } else { 0. })
                .max(0.0),
                height: field.height + self.inset(),
            };
            if let Some(label_clip) = label_clip.intersection(&clip) {
                renderer.fill_paragraph(
                    state.label.raw(),
                    Point::new(label_x, label_y),
                    label_color,
                    label_clip,
                );
            }
            let foot_color = if !self.enabled {
                alpha(c.on_surface, 0.38)
            } else if invalid {
                c.error
            } else {
                c.on_surface_variant
            };
            let y = field.y + field.height + if expressive { 2. } else { 4. };
            let end = field.x + field.width - 16. - state.counter_width;
            let start = field.x + 16.;
            let support_end = if self.counter.is_some() {
                end - 16.
            } else {
                end
            };
            if self.supporting.is_some()
                && let Some(clip) = clip.intersection(&Rectangle {
                    x: start,
                    width: (support_end - start).max(0.),
                    ..clip
                })
            {
                renderer.fill_paragraph(
                    state.supporting.raw(),
                    Point::new(start, y),
                    foot_color,
                    clip,
                );
            }
            if self.counter.is_some()
                && let Some(clip) = clip.intersection(&Rectangle {
                    x: end,
                    width: state.counter_width,
                    ..clip
                })
            {
                renderer.fill_paragraph(state.counter.raw(), Point::new(end, y), foot_color, clip);
            }
        });
    }
    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        if self.activate.is_some()
            && cursor.is_over(layout.child(0).bounds())
            && cursor.is_over(*viewport)
        {
            return mouse::Interaction::Pointer;
        }
        if self.trailing.present() && cursor.is_over(layout.child(2).bounds()) {
            return self.trailing.widget().mouse_interaction(
                &tree.children[2],
                layout.child(2),
                cursor,
                viewport,
                renderer,
            );
        }
        if self.read_only
            && self.enabled
            && cursor.is_over(layout.child(0).bounds())
            && cursor.is_over(*viewport)
        {
            return mouse::Interaction::Text;
        }
        self.native().mouse_interaction(
            &tree.children[0],
            layout.children().next().unwrap(),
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
        if self.suggestions.is_some() {
            return self.suggestions_overlay(tree, layout, viewport, translation);
        }
        self.native_mut().overlay(
            &mut tree.children[0],
            layout.children().next().unwrap(),
            renderer,
            viewport,
            translation,
        )
    }
}
fn paragraph(
    content: &str,
    width: f32,
    size: f32,
    height: f32,
    wrapping: text::Wrapping,
    font: iced::Font,
) -> text::Text<&str> {
    text::Text {
        content,
        bounds: Size::new(width.max(0.0), f32::INFINITY),
        size: size.into(),
        line_height: text::LineHeight::Absolute(height.into()),
        font,
        align_x: text::Alignment::Left,
        align_y: iced::alignment::Vertical::Top,
        shaping: text::Shaping::Advanced,
        wrapping,
    }
}
impl<'a, Message: Clone + 'a> From<TextField<'a, Message>> for Element<'a, Message> {
    fn from(value: TextField<'a, Message>) -> Self {
        Self::new(value)
    }
}
