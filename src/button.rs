//! Buttons with separate hover feedback and bounded pointer-origin press ripples.
use crate::{
    Element, Theme,
    expressive::split::{self, Side},
    motion::Transition,
    theme::{alpha, mix},
    tokens::{self, Motion},
};
use iced::advanced::{
    Clipboard, Layout, Shell, Widget, layout, overlay, renderer,
    widget::{Operation, Tree, tree},
};
use iced::{Border, Color, Event, Length, Rectangle, Renderer, Size, Vector, mouse, touch, window};
use std::{
    cell::{Cell, LazyCell, RefCell},
    rc::Rc,
};

/// Minimum layout area reserved for an action, in logical pixels.
/// Parents can constrain the area. Adjacent targets never extend beyond their
/// allocated space. Larger controls keep their full size.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TargetSize {
    /// Use the painted dimensions, preserving compact desktop layouts.
    #[default]
    Compact,
    /// Reserve at least 44 × 44 logical pixels.
    Pointer,
    /// Reserve at least 48 × 48 logical pixels.
    Touch,
}

impl TargetSize {
    pub const fn minimum(self) -> f32 {
        match self {
            Self::Compact => 0.0,
            Self::Pointer => 44.0,
            Self::Touch => 48.0,
        }
    }

    fn reserve(self, length: Length) -> Length {
        match length {
            Length::Fixed(n) => Length::Fixed(n.max(self.minimum())),
            other => other,
        }
    }
}

/// Material button treatment.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    #[default]
    Filled,
    Outlined,
    Text,
    Tonal,
    Elevated,
}

/// Coordinated current Material common-button sizes. Custom content keeps its
/// own typography/artwork; `button(label)` updates the label automatically.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ButtonSize {
    /// 32px container; 14px label and 20px icon.
    ExtraSmall,
    /// 40px container; 14px label and 20px icon.
    #[default]
    Small,
    /// 56px container; 16px label and 24px icon.
    Medium,
    /// 96px container; 24px label and 32px icon.
    Large,
    /// 136px container; 32px label and 40px icon.
    ExtraLarge,
}
impl ButtonSize {
    /// Visible container height in logical pixels.
    pub const fn height(self) -> f32 {
        match self {
            Self::ExtraSmall => 32.,
            Self::Small => 40.,
            Self::Medium => 56.,
            Self::Large => 96.,
            Self::ExtraLarge => 136.,
        }
    }
    /// Expected square artwork size for custom icon content.
    pub const fn icon_size(self) -> f32 {
        match self {
            Self::ExtraSmall | Self::Small => 20.,
            Self::Medium => 24.,
            Self::Large => 32.,
            Self::ExtraLarge => 40.,
        }
    }
    /// Label role used by the text constructor.
    pub const fn label(self) -> tokens::TypeScale {
        match self {
            Self::ExtraSmall | Self::Small => tokens::TypeScale::LabelLarge,
            Self::Medium => tokens::TypeScale::TitleMedium,
            Self::Large => tokens::TypeScale::HeadlineSmall,
            Self::ExtraLarge => tokens::TypeScale::HeadlineLarge,
        }
    }
    /// Artwork size for an icon-only button (small icon buttons use 24px).
    pub const fn icon_button_icon_size(self) -> f32 {
        match self {
            Self::Small => 24.,
            _ => self.icon_size(),
        }
    }
    fn icon_padding(self, width: IconButtonWidth) -> f32 {
        let values = match self {
            Self::ExtraSmall => [4., 6., 10.],
            Self::Small => [4., 8., 14.],
            Self::Medium => [12., 16., 24.],
            Self::Large => [16., 32., 48.],
            Self::ExtraLarge => [32., 48., 72.],
        };
        values[match width {
            IconButtonWidth::Narrow => 0,
            IconButtonWidth::Default => 1,
            IconButtonWidth::Wide => 2,
        }]
    }
    fn padding(self) -> f32 {
        match self {
            Self::ExtraSmall | Self::Small => 16.,
            Self::Medium => 24.,
            Self::Large => 48.,
            Self::ExtraLarge => 64.,
        }
    }
    fn square_radius(self, shapes: crate::ShapeScheme) -> f32 {
        shapes.radius(match self {
            Self::ExtraSmall | Self::Small => crate::ShapeScale::Medium,
            Self::Medium => crate::ShapeScale::Large,
            Self::Large | Self::ExtraLarge => crate::ShapeScale::ExtraLarge,
        })
    }
    fn pressed_radius(self, shapes: crate::ShapeScheme) -> f32 {
        shapes.radius(match self {
            Self::ExtraSmall | Self::Small => crate::ShapeScale::Small,
            Self::Medium => crate::ShapeScale::Medium,
            Self::Large | Self::ExtraLarge => crate::ShapeScale::Large,
        })
    }
}
/// Width treatment for icon-only actions, relative to the selected size.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum IconButtonWidth {
    /// Less horizontal padding.
    Narrow,
    /// Square container.
    #[default]
    Default,
    /// More horizontal padding.
    Wide,
}
/// Resting geometry for a common action. Selected toggles use the opposite shape.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ButtonShape {
    /// Fully rounded ends.
    #[default]
    Round,
    /// Size-specific rounded square corners.
    Square,
}

enum Press<'a, Message> {
    Message(Message),
    Deferred(Box<dyn Fn() -> Message + 'a>),
}

impl<Message: Clone> Press<'_, Message> {
    fn resolve(&self) -> Message {
        match self {
            Self::Message(message) => message.clone(),
            Self::Deferred(make) => make(),
        }
    }
}

/// A pointer and keyboard action. Omitting `on_press` makes it disabled.
/// Child content should be non-interactive; rows of text and icons are supported.
/// See the [rendered examples](crate::guide::components::button) for appearance variants and interaction.
pub struct Button<'a, Message> {
    content: Element<'a, Message>,
    label: Option<iced::widget::text::Fragment<'a>>,
    typography: crate::Typography,
    size: Option<ButtonSize>,
    shape: ButtonShape,
    shape_override: bool,
    motion_scheme: Option<crate::MotionScheme>,
    pressed_roles: Option<[crate::ShapeScale; 4]>,
    selected_radius: Option<crate::ShapeScale>,
    grouped: bool,
    split: Option<Side>,
    group_compression: (f32, f32),
    target_size: TargetSize,
    remove_target: bool,
    on_press: Option<Press<'a, Message>>,
    on_delete: Option<Box<Message>>,
    disabled: bool,
    variant: ButtonVariant,
    width: Length,
    height: Length,
    padding: iced::Padding,
    custom_padding: bool,
    radius: f32,
    radius_role: Option<crate::ShapeScale>,
    selected: bool,
    palette: Option<Box<dyn Fn(&Theme) -> (Color, Color) + 'a>>,
    icon: bool,
    icon_width: IconButtonWidth,
    toggle: bool,
    interactive_content: bool,
    content_disabled: bool,
    feedback_bounds: Option<fn(Layout<'_>) -> Rectangle>,
    min_height: f32,
    min_width: f32,
    segment: bool,
    corners: Option<iced::border::Radius>,
    corner_roles: Option<[crate::ShapeScale; 4]>,
    elevated: bool,
    chip: bool,
    chip_recipe: crate::Recipe,
    expressive: Option<bool>,
    chip_assist: bool,
    elevation: Option<(u8, u8)>,
    card: Option<(crate::SurfaceVariant, bool, bool)>,
    outline_color: Option<Box<dyn Fn(&Theme, bool) -> Color + 'a>>,
}
/// Construct a button with Material label typography.
/// Use `Button::new` for arbitrary passive iced content.
#[cfg_attr(iced_m3_doc_media, doc = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/generated/button-primary.md")))]
pub fn button<'a, Message: 'a>(
    label: impl iced::widget::text::IntoFragment<'a>,
) -> Button<'a, Message> {
    let label = label.into_fragment();
    let mut button = Button::new(crate::components::typography(
        label.clone(),
        tokens::TypeScale::Label,
    ));
    button.label = Some(label);
    button
}
impl<'a, Message: 'a> Button<'a, Message> {
    pub fn new(content: impl Into<Element<'a, Message>>) -> Self {
        Self {
            content: content.into(),
            label: None,
            typography: crate::Typography::default(),
            size: None,
            shape: ButtonShape::Round,
            shape_override: false,
            motion_scheme: None,
            pressed_roles: None,
            selected_radius: None,
            grouped: false,
            split: None,
            group_compression: (0.0, 0.0),
            target_size: TargetSize::Compact,
            remove_target: false,
            on_press: None,
            on_delete: None,
            disabled: false,
            variant: ButtonVariant::Filled,
            width: Length::Shrink,
            height: Length::Shrink,
            padding: [10.0, tokens::spacing::LG].into(),
            custom_padding: false,
            radius: tokens::shape::FULL,
            radius_role: Some(crate::ShapeScale::Full),
            selected: false,
            palette: None,
            icon: false,
            icon_width: IconButtonWidth::Default,
            toggle: false,
            interactive_content: false,
            content_disabled: false,
            feedback_bounds: None,
            min_width: 0.,
            min_height: tokens::size::BUTTON,
            segment: false,
            corners: None,
            corner_roles: None,
            elevated: false,
            chip: false,
            chip_recipe: crate::Recipe::Baseline,
            expressive: None,
            chip_assist: false,
            elevation: None,
            card: None,
            outline_color: None,
        }
    }
    fn enabled(&self) -> bool {
        !self.disabled && self.on_press.is_some()
    }
    /// Override enabled background and foreground while retaining state layers.
    pub fn palette(mut self, palette: impl Fn(&Theme) -> (Color, Color) + 'a) -> Self {
        self.palette = Some(Box::new(palette));
        self
    }
    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(Press::Message(message));
        self
    }
    pub fn on_press_maybe(mut self, message: Option<Message>) -> Self {
        self.on_press = message.map(Press::Message);
        self
    }
    // Expressive input chips have a second keyboard action on both targets.
    pub(crate) fn on_delete_maybe(mut self, message: Option<Message>) -> Self {
        self.on_delete = message.map(Box::new);
        self
    }
    pub(crate) fn on_press_with_maybe(mut self, make: Option<impl Fn() -> Message + 'a>) -> Self {
        self.on_press = make.map(|f| Press::Deferred(Box::new(f)));
        self
    }
    // Tabs and navigation accept values that need not implement Clone. Consume
    // the value on first activation and reuse its message until the next view.
    pub(crate) fn on_select<Value: 'a>(
        self,
        value: Value,
        handler: Option<Rc<dyn Fn(Value) -> Message + 'a>>,
    ) -> Self
    where
        Message: Clone,
    {
        self.on_press_with_maybe(handler.map(|handler| {
            let message = LazyCell::new(move || handler(value));
            move || LazyCell::force(&message).clone()
        }))
    }
    /// Disable interaction without discarding the handler (default: false).
    /// Builder order does not affect this override. Clearing it still requires
    /// a handler before the control can respond.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        if !self.custom_padding && self.size.is_none() && !self.icon {
            let horizontal = if variant == ButtonVariant::Text {
                12.0
            } else {
                tokens::spacing::LG
            };
            self.padding.left = horizontal;
            self.padding.right = horizontal;
        }
        self
    }
    /// Reserve a minimum hit area while retaining the button's visible size.
    /// A fixed width or height sizes the paint. Tight parents bound the target.
    pub fn target_size(mut self, size: TargetSize) -> Self {
        self.target_size = size;
        self
    }
    pub(crate) fn minimum_target(&self) -> f32 {
        self.target_size.minimum()
    }
    pub(crate) fn remove_target(mut self, enabled: bool) -> Self {
        self.remove_target = enabled;
        self
    }
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }
    pub fn padding(mut self, padding: impl Into<iced::Padding>) -> Self {
        self.padding = padding.into();
        self.custom_padding = true;
        self
    }
    /// Override theme-provided shape feedback. This controls press/selection
    /// morphing only; sizes and motion schemes remain independently configurable.
    pub fn expressive(mut self, expressive: bool) -> Self {
        self.expressive = Some(expressive);
        self
    }
    /// Apply a current Material common-button recipe, including label typography,
    /// minimum height, padding and outline width. Explicit padding is preserved.
    /// Arbitrary `Button::new` content retains its own font/icon sizing.
    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = Some(size);
        self.min_height = size.height();
        if !self.custom_padding && self.icon {
            self.padding = [
                (size.height() - size.icon_button_icon_size()) / 2.,
                size.icon_padding(self.icon_width),
            ]
            .into();
        } else if !self.custom_padding {
            self.padding = [
                ((size.height() - self.typography.style(size.label()).line_height) / 2.0).max(0.0),
                size.padding(),
            ]
            .into();
        }
        if let Some(label) = &self.label {
            self.content = self.typography.text(label.clone(), size.label()).into();
        }
        self
    }
    pub(crate) fn with_typography(mut self, typography: crate::Typography) -> Self {
        self.typography = typography;
        if let Some(label) = &self.label {
            let size = self.size.unwrap_or_default();
            self.content = self.typography.text(label.clone(), size.label()).into();
            if !self.custom_padding {
                let padding = ((size.height() - self.typography.style(size.label()).line_height)
                    / 2.0)
                    .max(0.0);
                self.padding.top = padding;
                self.padding.bottom = padding;
            }
        }
        self
    }
    /// Choose narrow, square, or wide geometry for `icon_button`.
    /// Explicit `.width(...)` takes precedence; arbitrary artwork is not resized.
    /// This setting has no effect on a common text button.
    pub fn icon_width(mut self, width: IconButtonWidth) -> Self {
        self.icon_width = width;
        if self.icon {
            let size = self.size.unwrap_or_default();
            self = self.size(size);
        }
        self
    }
    fn dimensions(&self) -> Size<Length> {
        let size = self.size.unwrap_or_default();
        Size::new(
            if self.icon && self.width == Length::Shrink {
                (size.icon_button_icon_size() + size.icon_padding(self.icon_width) * 2.).into()
            } else if self.remove_target
                && let Length::Fixed(width) = self.width
            {
                width.max(2.0 * self.minimum_target()).into()
            } else {
                self.width
            },
            if self.icon && self.height == Length::Shrink {
                size.height().into()
            } else {
                self.height
            },
        )
    }
    /// Choose round or rounded-square geometry without changing the motion scheme.
    /// Enables size-specific shape feedback unless `.expressive(false)` is set.
    pub fn shape(mut self, shape: ButtonShape) -> Self {
        self.shape = shape;
        self.shape_override = true;
        if self.size.is_none() {
            self = self.size(ButtonSize::Small);
        }
        self
    }
    /// Override shared springs for this control. Reduced motion still wins.
    pub fn motion_scheme(mut self, scheme: crate::MotionScheme) -> Self {
        self.motion_scheme = Some(scheme);
        self
    }
    pub(crate) fn pressed_roles(mut self, roles: [crate::ShapeScale; 4]) -> Self {
        self.pressed_roles = Some(roles);
        self
    }
    pub(crate) fn corner_roles(mut self, roles: [crate::ShapeScale; 4]) -> Self {
        self.corner_roles = Some(roles);
        self.corners = None;
        self.radius_role = None;
        self
    }
    /// Shared shape transition for segmented lists and vertical menus.
    pub(crate) fn collection_item(
        mut self,
        selected: bool,
        outer: crate::ShapeScale,
        first: bool,
        last: bool,
    ) -> Self {
        let top = if first {
            outer
        } else {
            crate::ShapeScale::ExtraSmall
        };
        let bottom = if last {
            outer
        } else {
            crate::ShapeScale::ExtraSmall
        };
        self.selected_radius = Some(outer);
        self.selected(selected)
            .corner_roles([top, top, bottom, bottom])
            .pressed_roles([crate::ShapeScale::Medium; 4])
            .expressive(true)
    }
    pub(crate) fn press_amount(tree: &Tree) -> f32 {
        tree.state.downcast_ref::<State>().shape.value
    }
    pub(crate) fn compression_limit(&self) -> f32 {
        self.padding.left.min(self.padding.right)
    }
    pub(crate) fn compression_capacity(&self) -> f32 {
        self.padding.left + self.padding.right
    }
    pub(crate) fn grouped(mut self) -> Self {
        self.grouped = true;
        if self.expressive.is_none() {
            self.expressive = Some(true);
        }
        self
    }
    pub(crate) fn group_compression(&mut self, left: f32, right: f32) {
        self.group_compression = (left, right);
    }
    pub(crate) fn group_spacing(&self) -> f32 {
        match self.size.unwrap_or_default() {
            ButtonSize::ExtraSmall => 18.0,
            ButtonSize::Small => 12.0,
            ButtonSize::Medium | ButtonSize::Large | ButtonSize::ExtraLarge => 8.0,
        }
    }
    pub fn corner_radius(mut self, radius: iced::border::Radius) -> Self {
        self.corners = Some(radius);
        self.corner_roles = None;
        self.radius_role = None;
        self
    }
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius.max(0.0);
        self.corner_roles = None;
        self.radius_role = None;
        self
    }
    /// Follow a theme shape role instead of an explicit corner radius.
    pub fn shape_role(mut self, role: crate::ShapeScale) -> Self {
        self.radius_role = Some(role);
        self.corners = None;
        self.corner_roles = None;
        self
    }
    /// Opt into toggle styling, with application-owned selection state.
    ///
    /// Even `selected(false)` configures a toggle: common Filled toggles rest on
    /// `surface_container`, while ordinary Filled actions use `primary`.
    /// Configure every selectable item with `.selected(is_selected)`, including
    /// unselected items in a button group.
    /// Common Filled/Elevated, Tonal, and Outlined toggles use their respective
    /// selected palettes; enabled selected Outlined toggles have no outline. Icon
    /// buttons retain their own variant recipes. Shape feedback is preserved.
    /// Text toggles are a library extension and retain their selected
    /// `secondary_container` fill. Explicit [`Self::palette`] overrides win for
    /// enabled buttons. Update this value when handling the activation message.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self.toggle = true;
        self
    }
    pub(crate) fn icon_style(mut self) -> Self {
        self.icon = true;
        self.padding = 8.0.into();
        self
    }
    pub(crate) fn elevated_style(mut self) -> Self {
        self.elevated = true;
        self
    }
    pub(crate) fn chip_style(
        mut self,
        selected: bool,
        assist: bool,
        recipe: crate::Recipe,
    ) -> Self {
        self.chip = true;
        self.chip_recipe = recipe;
        self.chip_assist = assist;
        self.selected = selected;
        self
    }
    pub(crate) fn card_state(
        mut self,
        variant: crate::SurfaceVariant,
        disabled: bool,
        dragged: bool,
    ) -> Self {
        self.card = Some((variant, disabled, dragged));
        self
    }
    pub(crate) fn elevation_levels(mut self, resting: u8, hovered: u8) -> Self {
        self.elevation = Some((resting, hovered));
        self
    }
    pub(crate) fn outline_color(mut self, color: impl Fn(&Theme, bool) -> Color + 'a) -> Self {
        self.outline_color = Some(Box::new(color));
        self
    }
    pub(crate) fn split_side(mut self, side: Side) -> Self {
        self.split = Some(side);
        self.expressive = Some(false);
        self
    }
    pub(crate) fn minimum_width(mut self, width: f32) -> Self {
        self.min_width = width;
        self
    }
    pub(crate) fn minimum_height(mut self, height: f32) -> Self {
        self.min_height = height;
        self
    }
    pub(crate) fn segment_style(mut self, selected: bool, corners: iced::border::Radius) -> Self {
        self.segment = true;
        self.selected = selected;
        self.corners = Some(corners);
        self
    }
    /// List rows give interactive children first refusal of input.
    pub(crate) fn interactive_children(mut self, disabled: bool) -> Self {
        self.interactive_content = true;
        self.content_disabled = disabled;
        self
    }
    pub(crate) fn feedback_bounds(mut self, bounds: fn(Layout<'_>) -> Rectangle) -> Self {
        self.feedback_bounds = Some(bounds);
        self
    }
}

struct State {
    paint: Size,
    focus: crate::focus::Focus,
    keyboard_pressed: bool,
    finger: Option<touch::Finger>,
    shape: Transition,
    shape_enabled: Cell<bool>,
    selected_shape: Transition,
    pressed: bool,
    layer: Transition,
    ripple: crate::ripple::PressRipple,
    origin: iced::Point,
    ripple_image: crate::ripple::Cache,
    shadow: crate::elevation::TransitionCache,
    motion: Cell<Motion>,
    content_disabled: bool,
    selection: Transition,
}
impl State {
    fn surface(&self, target: Rectangle) -> Rectangle {
        Rectangle {
            x: target.x + (target.width - self.paint.width) / 2.,
            y: target.y + (target.height - self.paint.height) / 2.,
            width: self.paint.width,
            height: self.paint.height,
        }
    }
}
impl Default for State {
    fn default() -> Self {
        Self {
            paint: Size::ZERO,
            focus: crate::focus::Focus::default(),
            keyboard_pressed: false,
            finger: None,
            shape: Transition::standard(0.0),
            shape_enabled: Cell::new(false),
            selected_shape: Transition::standard(0.0),
            pressed: false,
            layer: Transition::new(0.0),
            ripple: crate::ripple::PressRipple::new(),
            origin: iced::Point::new(0.5, 0.5),
            ripple_image: RefCell::new(None),
            shadow: Default::default(),
            motion: Cell::new(Motion::default()),
            content_disabled: false,
            selection: Transition::standard(0.0),
        }
    }
}

impl<Message: Clone> Widget<Message, Theme, Renderer> for Button<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }
    fn state(&self) -> tree::State {
        tree::State::new(State {
            selection: Transition::standard(f32::from(self.selected)),
            selected_shape: Transition::standard(f32::from(self.selected)),
            ..State::default()
        })
    }
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }
    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
        if self.content_disabled && !tree.state.downcast_ref::<State>().content_disabled {
            tree.children[0] = Tree::new(&self.content);
        }
        let state = tree.state.downcast_mut::<State>();
        if !self.enabled() {
            if self.chip && self.interactive_content && !self.content_disabled {
                // A removable chip may lose its primary callback mid-gesture.
                state.pressed = false;
                state.finger = None;
                state.keyboard_pressed = false;
                iced::advanced::widget::operation::Focusable::unfocus(&mut state.focus);
            } else {
                *state = State::default();
            }
        }
        state.content_disabled = self.content_disabled;
    }
    fn size(&self) -> Size<Length> {
        let size = self.dimensions();
        Size::new(
            self.target_size.reserve(size.width),
            self.target_size.reserve(size.height),
        )
    }
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let mut padding = self.padding;
        let left = padding.left - self.group_compression.0;
        let right = padding.right - self.group_compression.1;
        // A group spring may briefly consume more than one side's padding.
        // Borrow the excess from the other side before reducing content space.
        padding.left = (left + right.min(0.0)).max(0.0);
        padding.right = (right + left.min(0.0)).max(0.0);
        let dimensions = self.dimensions();
        let minimum = self.minimum_target();
        // A shrinking row measures the label first. Reserve the menu width
        // before measuring it, sharing the space if both halves cannot fit.
        let limits = if let Some(Side::Leading(trailing)) = self.split {
            let width = limits.max().width;
            limits.max_width(width - trailing.min(width / 2.))
        } else {
            *limits
        };
        let visual_limits = limits
            .min_width(self.min_width)
            .min_height(match dimensions.height {
                Length::Fixed(h) => h,
                _ => self.min_height,
            })
            .width(dimensions.width)
            .height(dimensions.height);
        let mut child_limits = visual_limits.shrink(padding).loose();
        if self.remove_target {
            // Let the trailing button use the full target height, including the
            // transparent strips above and below the chip. Reserve both actions.
            let max = child_limits.max();
            let height = max.height.max(minimum).min(limits.max().height);
            let width = (minimum * 2.0 - padding.x()).clamp(0.0, max.width.max(0.0));
            child_limits = layout::Limits::with_compression(
                Size::new(width, height),
                Size::new(max.width, height),
                child_limits.compression(),
            );
        }
        let mut content =
            self.content
                .as_widget_mut()
                .layout(&mut tree.children[0], renderer, &child_limits);
        let size = content.size();
        let padding = padding.fit(size, visual_limits.max());
        let inner =
            visual_limits
                .shrink(padding)
                .resolve(dimensions.width, dimensions.height, size);
        let paint = inner.expand(padding);
        let target = Size::new(
            paint.width.max(minimum).min(limits.max().width),
            paint.height.max(minimum).min(limits.max().height),
        );
        content.move_to_mut((
            padding.left + (inner.width - size.width) / 2.0 + (target.width - paint.width) / 2.0,
            padding.top + (inner.height - size.height) / 2.0 + (target.height - paint.height) / 2.0,
        ));
        tree.state.downcast_mut::<State>().paint = paint;
        layout::Node::with_children(target, vec![content])
    }
    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if self.enabled() {
            let state = tree.state.downcast_mut::<State>();
            let id = state.focus.id.clone();
            let mut target = layout.bounds();
            if self.remove_target {
                target.width -= self.minimum_target().min(target.width / 2.);
            }
            operation.focusable(Some(&id), target, &mut state.focus);
            operation.custom(Some(&id), target, &mut state.focus);
        }
        if self.content_disabled {
            self.content.as_widget_mut().operate(
                &mut tree.children[0],
                layout.child(0),
                renderer,
                &mut Passive(operation),
            );
            return;
        }
        operation.container(None, layout.bounds());
        operation.traverse(&mut |op| {
            self.content.as_widget_mut().operate(
                &mut tree.children[0],
                layout.children().next().unwrap(),
                renderer,
                op,
            )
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
        // iced supplies a translated cursor inside scrollables. Preserve it and
        // levitating cursors when a higher layer owns the interaction.
        let finger = match event {
            Event::Touch(
                touch::Event::FingerPressed { id, .. }
                | touch::Event::FingerMoved { id, .. }
                | touch::Event::FingerLifted { id, .. }
                | touch::Event::FingerLost { id, .. },
            ) => Some(*id),
            _ => None,
        };
        let mut child_captured = false;
        if matches!(event, Event::Window(_)) || (self.interactive_content && !self.content_disabled)
        {
            let mut messages = Vec::new();
            let mut local = Shell::new(&mut messages);
            self.content.as_widget_mut().update(
                &mut tree.children[0],
                event,
                layout.children().next().unwrap(),
                cursor,
                renderer,
                clipboard,
                &mut local,
                viewport,
            );
            child_captured = local.is_event_captured() || !local.is_empty();
            shell.merge(local, std::convert::identity);
        }
        let state = tree.state.downcast_mut::<State>();
        let was_pressed = state.pressed;
        if child_captured {
            state.pressed = false;
            state.finger = None;
        }
        if !self.enabled() && !(self.chip && self.interactive_content && !self.content_disabled) {
            return;
        }
        // Match draw's clip, including the gap between a padded hit target
        // and its surface. Leave focus and child lifecycle updates intact.
        if !state.surface(layout.bounds()).intersects(viewport) {
            state.pressed = false;
            state.finger = None;
            state.keyboard_pressed = false;
            state.focus.key = None;
            state.ripple = crate::ripple::PressRipple::new();
            state.layer = Transition::new(0.0);
            state.selection = Transition::standard(f32::from(self.selected));
            state.selected_shape = Transition::standard(f32::from(
                self.split.as_ref().map_or(self.selected, Side::open),
            ));
            state.shape = Transition::standard(f32::from(
                self.split.is_some()
                    && state.focus.focused
                    && state.focus.visible
                    && !state.focus.suppressed,
            ));
            return;
        }
        let child_target = self.interactive_content
            && self.content.as_widget().mouse_interaction(
                &tree.children[0],
                layout.child(0),
                cursor,
                viewport,
                renderer,
            ) != mouse::Interaction::None;
        let over = !child_captured
            && !child_target
            && cursor.is_over(layout.bounds())
            && cursor.is_over(*viewport);
        if state.keyboard_pressed && state.focus.key.is_none() {
            state.pressed = false;
            state.keyboard_pressed = false;
        }
        let now = match event {
            Event::Window(window::Event::RedrawRequested(now)) => *now,
            _ => crate::motion::now(),
        };
        if self.segment || self.chip {
            let changed = state.selection.set_motion(
                f32::from(self.selected),
                now,
                state.motion.get().medium,
                state.motion.get().effects(crate::MotionSpeed::Fast),
            );
            if state.selection.tick(now) || changed {
                shell.request_redraw();
            }
        }
        match event {
            Event::Keyboard(iced::keyboard::Event::KeyPressed {
                key:
                    iced::keyboard::Key::Named(
                        iced::keyboard::key::Named::Delete | iced::keyboard::key::Named::Backspace,
                    ),
                repeat,
                modifiers,
                ..
            }) if state.focus.focused
                && self.enabled()
                && !child_captured
                && modifiers.is_empty()
                && self.on_delete.is_some() =>
            {
                if !repeat
                    && !state.pressed
                    && let Some(message) = &self.on_delete
                {
                    shell.publish(message.as_ref().clone());
                }
                shell.capture_event();
            }
            Event::Keyboard(iced::keyboard::Event::KeyPressed {
                key: iced::keyboard::Key::Named(key),
                repeat,
                ..
            }) if state.focus.focused
                && self.enabled()
                && matches!(
                    key,
                    iced::keyboard::key::Named::Enter | iced::keyboard::key::Named::Space
                ) =>
            {
                if !repeat && !state.pressed {
                    state.keyboard_pressed = true;
                    state.focus.key = Some(*key);
                    state.pressed = true;
                    state.origin = iced::Point::new(0.5, 0.5);
                    state.ripple.start(now, state.motion.get());
                }
                shell.capture_event();
                shell.request_redraw();
            }
            Event::Keyboard(iced::keyboard::Event::KeyReleased {
                key: iced::keyboard::Key::Named(key),
                ..
            }) if state.focus.key == Some(*key) => {
                state.focus.key = None;
                state.keyboard_pressed = false;
                state.pressed = false;
                if state.focus.focused
                    && let Some(press) = &self.on_press
                {
                    shell.publish(press.resolve());
                }
                shell.capture_event();
                shell.request_redraw();
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. })
                if over && self.enabled() && !state.pressed =>
            {
                state.finger = finger;
                state.pressed = true;
                state.focus.focused = true;
                state.focus.visible = false;
                let bounds = state.surface(layout.bounds());
                if let Some(point) = cursor.position() {
                    state.origin = iced::Point::new(
                        ((point.x - bounds.x) / bounds.width.max(1.0)).clamp(0.0, 1.0),
                        ((point.y - bounds.y) / bounds.height.max(1.0)).clamp(0.0, 1.0),
                    );
                }
                state.ripple.start(now, state.motion.get());
                shell.request_redraw();
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. })
                if state.pressed && !state.keyboard_pressed && state.finger == finger =>
            {
                state.finger = None;
                state.pressed = false;
                if over && let Some(press) = &self.on_press {
                    shell.publish(press.resolve());
                }
                shell.capture_event();
            }
            Event::Touch(touch::Event::FingerLost { .. }) if state.finger == finger => {
                state.pressed = false;
                state.finger = None;
                shell.capture_event();
                shell.request_redraw();
            }
            Event::Window(window::Event::Unfocused) | Event::Mouse(mouse::Event::CursorLeft) => {
                state.pressed = false;
                state.finger = None;
                state.focus.key = None;
            }
            _ => {}
        }
        if let Some(side) = &self.split {
            let motion = state.motion.get();
            let active = over
                || state.pressed
                || (state.focus.focused && state.focus.visible && !state.focus.suppressed);
            let changed = state.shape.set_motion(
                f32::from(self.enabled() && active),
                now,
                motion.short,
                motion.spatial(crate::MotionSpeed::Fast),
            );
            // The split arrow always uses Standard spatial motion, even in
            // an Expressive theme. Zero duration still settles immediately.
            let rotated = state.selected_shape.set_motion(
                f32::from(side.open()),
                now,
                motion.medium,
                Some(crate::MotionScheme::standard().fast_spatial),
            );
            if state.shape.tick(now) | state.selected_shape.tick(now) | changed | rotated {
                shell.request_redraw();
            }
        } else if state.shape_enabled.get() || self.grouped {
            let motion = state.motion.get();
            let changed = state.shape.set_motion(
                f32::from(state.pressed),
                now,
                motion.short,
                motion.spatial(crate::MotionSpeed::Fast),
            );
            let selected = state.selected_shape.set_motion(
                f32::from(self.selected),
                now,
                motion.short,
                motion.spatial(crate::MotionSpeed::Fast),
            );
            let active = state.shape.tick(now) | state.selected_shape.tick(now);
            if changed || selected || active {
                shell.request_redraw();
            }
        } else {
            state.shape = Transition::standard(0.0);
            state.selected_shape = Transition::standard(f32::from(self.selected));
        }
        if (was_pressed && !state.pressed) || (state.pressed && !over && !state.keyboard_pressed) {
            state.ripple.release(
                now,
                state.motion.get(),
                !over
                    && !matches!(
                        event,
                        Event::Keyboard(iced::keyboard::Event::KeyReleased { .. })
                    ),
            );
        }
        if state.ripple.tick(now, state.motion.get()) {
            shell.request_redraw();
        }
        let target = if over { tokens::state::HOVER } else { 0.0 };
        if state.layer.set_motion(
            target,
            now,
            state.motion.get().short,
            state.motion.get().effects(crate::MotionSpeed::Fast),
        ) {
            shell.request_redraw();
        }
        if let Event::Window(window::Event::RedrawRequested(_)) = event
            && state.layer.tick(now)
        {
            shell.request_redraw();
        }
    }
    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        use iced::advanced::Renderer as _;
        let state = tree.state.downcast_ref::<State>();
        let bounds = state.surface(layout.bounds());
        let Some(clip) = bounds.intersection(viewport) else {
            return;
        };
        let mut motion = theme.effective_motion();
        motion.scheme = self.motion_scheme.or(motion.scheme);
        let shape_enabled = self.expressive.unwrap_or(
            self.shape_override
                || (theme.action_shape_motion
                    && !self.chip
                    && !self.segment
                    && self.card.is_none()
                    && !self.interactive_content
                    && self.corners.is_none()
                    && self.radius_role == Some(crate::ShapeScale::Full)),
        );
        if (shape_enabled || self.grouped) && motion.scheme.is_none() {
            motion.scheme = Some(crate::MotionScheme::expressive());
        }
        state.motion.set(motion);
        state.shape_enabled.set(shape_enabled);
        let c = theme.colors;
        let enabled = self.enabled() || (self.interactive_content && !self.content_disabled);
        let focused = state.focus.focused && state.focus.visible && !state.focus.suppressed;
        let split_open = if matches!(self.split, Some(Side::Trailing(_))) {
            state.selected_shape.value.clamp(0., 1.)
        } else {
            0.
        };
        let layer_opacity = if focused {
            if self.icon && self.variant == ButtonVariant::Outlined {
                tokens::state::OUTLINED_ICON_FOCUS
            } else {
                tokens::state::FOCUS
            }
        } else {
            state.layer.value
        };
        let dragged = self
            .card
            .is_some_and(|(_, disabled, dragged)| dragged && !disabled);
        let enabled = enabled || dragged;
        let layer_opacity = layer_opacity.max(tokens::state::PRESSED * split_open);
        let layer_opacity = if dragged {
            tokens::state::DRAGGED
        } else {
            layer_opacity
        };
        let (background, foreground) = if let Some((variant, true, _)) = self.card {
            (
                match variant {
                    crate::SurfaceVariant::Filled => alpha(c.surface_variant, 0.38),
                    crate::SurfaceVariant::Elevated => alpha(c.surface, 0.38),
                    crate::SurfaceVariant::Outlined => c.surface,
                },
                alpha(c.on_surface, 0.38),
            )
        } else if self.segment || self.chip {
            if enabled {
                (
                    if self.chip && self.variant == ButtonVariant::Elevated {
                        mix(
                            c.surface_container_low,
                            c.secondary_container,
                            state.selection.value,
                        )
                    } else {
                        alpha(c.secondary_container, state.selection.value)
                    },
                    mix(
                        if self.chip && !self.chip_assist {
                            c.on_surface_variant
                        } else {
                            c.on_surface
                        },
                        c.on_secondary_container,
                        state.selection.value,
                    ),
                )
            } else {
                (
                    if self.selected || (self.chip && self.variant == ButtonVariant::Elevated) {
                        alpha(c.on_surface, 0.12)
                    } else {
                        Color::TRANSPARENT
                    },
                    alpha(c.on_surface, 0.38),
                )
            }
        } else if !enabled && self.selected_radius.is_none() {
            // Collection palettes keep the group surface behind disabled rows.
            (
                if matches!(
                    self.variant,
                    ButtonVariant::Filled | ButtonVariant::Tonal | ButtonVariant::Elevated
                ) || (self.icon && self.selected && self.variant == ButtonVariant::Outlined)
                {
                    alpha(c.on_surface, 0.12)
                } else {
                    Color::TRANSPARENT
                },
                alpha(c.on_surface, 0.38),
            )
        } else if let Some(palette) = &self.palette {
            palette(theme)
        } else if self.icon {
            match self.variant {
                ButtonVariant::Elevated => (c.surface_container_low, c.primary),
                ButtonVariant::Text => (
                    Color::TRANSPARENT,
                    if self.selected {
                        c.primary
                    } else {
                        c.on_surface_variant
                    },
                ),
                ButtonVariant::Outlined if self.selected => {
                    (c.inverse_surface, c.inverse_on_surface)
                }
                ButtonVariant::Outlined => (
                    Color::TRANSPARENT,
                    if state.pressed {
                        c.on_surface
                    } else {
                        c.on_surface_variant
                    },
                ),
                ButtonVariant::Filled if self.toggle && !self.selected => {
                    (c.surface_container_highest, c.primary)
                }
                ButtonVariant::Filled => (c.primary, c.on_primary),
                ButtonVariant::Tonal if self.toggle && !self.selected => {
                    (c.surface_container_highest, c.on_surface_variant)
                }
                ButtonVariant::Tonal => (c.secondary_container, c.on_secondary_container),
            }
        } else if self.toggle {
            match (self.variant, self.selected) {
                (ButtonVariant::Filled, false) => (c.surface_container, c.on_surface_variant),
                (ButtonVariant::Filled | ButtonVariant::Elevated, true) => {
                    (c.primary, c.on_primary)
                }
                (ButtonVariant::Tonal, false) => (c.secondary_container, c.on_secondary_container),
                (ButtonVariant::Tonal, true) => (c.secondary, c.on_secondary),
                (ButtonVariant::Elevated, false) => (c.surface_container_low, c.primary),
                (ButtonVariant::Outlined, false) => (Color::TRANSPARENT, c.on_surface_variant),
                (ButtonVariant::Outlined, true) => (c.inverse_surface, c.inverse_on_surface),
                // Text has no reference toggle recipe; retain the library extension.
                (ButtonVariant::Text, false) => (Color::TRANSPARENT, c.primary),
                (ButtonVariant::Text, true) => (c.secondary_container, c.on_secondary_container),
            }
        } else {
            match self.variant {
                ButtonVariant::Elevated => (c.surface_container_low, c.primary),
                ButtonVariant::Filled => (c.primary, c.on_primary),
                ButtonVariant::Tonal => (c.secondary_container, c.on_secondary_container),
                ButtonVariant::Outlined | ButtonVariant::Text => (Color::TRANSPARENT, c.primary),
            }
        };
        let mut radius = self
            .corner_roles
            .map(|roles| theme.shapes.mixed(roles))
            .or(self.corners)
            .unwrap_or_else(|| {
                self.radius_role
                    .map_or(self.radius, |role| theme.shapes.radius(role))
                    .into()
            });
        if (self.size.is_some() || shape_enabled)
            && self.corners.is_none()
            && self.corner_roles.is_none()
            && self.radius_role == Some(crate::ShapeScale::Full)
        {
            let size = self.size.unwrap_or_default();
            let round = bounds.height / 2.0;
            let square = size.square_radius(theme.shapes).min(round);
            let (rest, selected) = match self.shape {
                ButtonShape::Round => (round, square),
                ButtonShape::Square => (square, round),
            };
            let amount = if shape_enabled && enabled {
                state.selected_shape.value
            } else {
                f32::from(self.selected)
            };
            radius = (rest + (selected - rest) * amount).clamp(0.0, round).into();
        }
        let expressive_chip = self.chip && self.chip_recipe == crate::Recipe::Expressive;
        if self.pressed_roles.is_some() || expressive_chip {
            let amount = if expressive_chip && enabled {
                state.selection.value
            } else if shape_enabled && enabled {
                state.selected_shape.value
            } else {
                f32::from(self.selected)
            };
            let round = bounds.height.min(bounds.width) / 2.;
            let target = self
                .selected_radius
                .map_or(round, |role| theme.shapes.radius(role).min(round));
            let selected = |r: f32| r.min(round) + (target - r.min(round)) * amount.clamp(0., 1.);
            radius = iced::border::Radius {
                top_left: selected(radius.top_left),
                top_right: selected(radius.top_right),
                bottom_left: selected(radius.bottom_left),
                bottom_right: selected(radius.bottom_right),
            };
        }
        if shape_enabled {
            let pressed = self
                .pressed_roles
                .map(|roles| theme.shapes.mixed(roles))
                .unwrap_or(
                    self.size
                        .unwrap_or_default()
                        .pressed_radius(theme.shapes)
                        .into(),
                );
            let shrink = |value: f32, target: f32| {
                let limit = bounds.height.min(bounds.width) / 2.0;
                let value = value.min(limit);
                (value + (target.min(limit) - value) * state.shape.value).clamp(0.0, limit)
            };
            radius = iced::border::Radius {
                top_left: shrink(radius.top_left, pressed.top_left),
                top_right: shrink(radius.top_right, pressed.top_right),
                bottom_left: shrink(radius.bottom_left, pressed.bottom_left),
                bottom_right: shrink(radius.bottom_right, pressed.bottom_right),
            };
        }
        if let Some(side) = &self.split {
            radius = side.radius(
                self.size.unwrap_or_default(),
                theme.shapes,
                bounds,
                state.shape.value,
                split_open,
            );
        }
        let border = Border {
            radius,
            width: if self.chip && self.variant == ButtonVariant::Elevated {
                0.0
            } else if self.chip {
                if enabled {
                    1.0 - state.selection.value
                } else if self.selected {
                    0.0
                } else {
                    1.0
                }
            } else if self.variant == ButtonVariant::Outlined
                && !((self.icon || (self.toggle && enabled)) && self.selected)
            {
                match self.size {
                    Some(ButtonSize::Large) => 2.0,
                    Some(ButtonSize::ExtraLarge) => 3.0,
                    _ => tokens::size::OUTLINE,
                }
            } else {
                0.0
            },
            color: if enabled {
                if let Some(color) = &self.outline_color {
                    color(theme, focused)
                } else if expressive_chip {
                    if focused {
                        c.on_surface_variant
                    } else {
                        c.outline_variant
                    }
                } else if self.chip && focused {
                    if self.chip_assist {
                        c.on_surface
                    } else {
                        c.on_surface_variant
                    }
                } else if focused && !self.icon && !self.segment {
                    c.primary
                } else {
                    c.outline
                }
            } else {
                alpha(
                    if self.card.is_some() {
                        c.outline
                    } else {
                        c.on_surface
                    },
                    0.12,
                )
            },
        };
        let elevation = self.elevation.or_else(|| {
            if self.elevated {
                Some((3, 4))
            } else if self.variant == ButtonVariant::Elevated {
                Some((1, 2))
            } else if !self.icon
                && !self.chip
                && !self.segment
                && self.palette.is_none()
                && matches!(self.variant, ButtonVariant::Filled | ButtonVariant::Tonal)
            {
                Some((0, 1))
            } else {
                None
            }
        });
        let elevation = match self.card {
            Some((variant, false, true)) => {
                let level = if variant == crate::SurfaceVariant::Elevated {
                    4
                } else {
                    3
                };
                Some((level, level))
            }
            Some((crate::SurfaceVariant::Elevated, true, _)) => Some((1, 1)),
            _ => elevation.filter(|_| enabled),
        };
        if let Some((resting, hovered)) = elevation {
            let amount = if state.pressed {
                0.0
            } else {
                (state.layer.value / tokens::state::HOVER).clamp(0.0, 1.0)
            };
            crate::elevation::draw_transition(
                renderer,
                theme,
                bounds,
                radius,
                (resting, hovered),
                amount,
                *viewport,
                &state.shadow,
            );
        }

        renderer.with_layer(clip, |renderer| {
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border,
                    ..Default::default()
                },
                background,
            );
            if enabled && layer_opacity > 0.0 && self.feedback_bounds.is_none() {
                // A shape-matched state layer avoids rectangular ripple leakage at rounded corners.
                renderer.fill_quad(
                    renderer::Quad {
                        bounds: self.feedback_bounds.map_or(bounds, |area| area(layout)),
                        border: Border {
                            radius,
                            ..Default::default()
                        },
                        ..Default::default()
                    },
                    alpha(foreground, layer_opacity),
                );
            }
            if enabled && self.feedback_bounds.is_none() && state.ripple.opacity.value > 0.0 {
                crate::ripple::draw_bounded(
                    renderer,
                    bounds,
                    clip,
                    radius,
                    state.origin,
                    state.ripple.expansion.value,
                    alpha(
                        foreground,
                        tokens::state::PRESSED * state.ripple.opacity.value,
                    ),
                    &state.ripple_image,
                );
            }
            if matches!(self.split, Some(Side::Trailing(_))) {
                split::arrow(
                    renderer,
                    self.size.unwrap_or_default(),
                    bounds,
                    foreground,
                    split_open,
                    clip,
                );
            } else {
                self.content.as_widget().draw(
                    &tree.children[0],
                    renderer,
                    theme,
                    &renderer::Style {
                        // Keep the disabled foreground's alpha: the renderer must
                        // blend it over this button's actual parent/container. An
                        // opaque sRGB mix against the page surface nearly vanishes
                        // on raised dark surfaces with wgpu's linear compositing.
                        text_color: foreground,
                    },
                    layout.children().next().unwrap(),
                    cursor,
                    &clip,
                );
            }
            if enabled && state.focus.focused && state.focus.visible && !state.focus.suppressed {
                renderer.fill_quad(
                    renderer::Quad {
                        bounds: Rectangle {
                            x: bounds.x + 2.0,
                            y: bounds.y + 2.0,
                            width: (bounds.width - 4.0).max(0.0),
                            height: (bounds.height - 4.0).max(0.0),
                        },
                        border: Border {
                            width: 2.0,
                            color: foreground,
                            radius,
                        },
                        ..Default::default()
                    },
                    Color::TRANSPARENT,
                );
            }
            if enabled
                && layer_opacity > 0.0
                && let Some(area) = self.feedback_bounds
            {
                renderer.fill_quad(
                    renderer::Quad {
                        bounds: area(layout),
                        border: Border {
                            radius,
                            ..Default::default()
                        },
                        ..Default::default()
                    },
                    alpha(foreground, layer_opacity),
                );
            }
            if enabled
                && state.ripple.opacity.value > 0.0
                && let Some(area) = self.feedback_bounds
            {
                let feedback = area(layout);
                crate::ripple::draw_bounded(
                    renderer,
                    feedback,
                    clip,
                    radius,
                    iced::Point::new(0.5, 0.5),
                    state.ripple.expansion.value,
                    alpha(
                        foreground,
                        tokens::state::PRESSED * state.ripple.opacity.value,
                    ),
                    &state.ripple_image,
                );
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
        if self.interactive_content && !self.content_disabled {
            let interaction = self.content.as_widget().mouse_interaction(
                &tree.children[0],
                layout.child(0),
                cursor,
                viewport,
                renderer,
            );
            if interaction != mouse::Interaction::None {
                return interaction;
            }
        }
        if self.enabled() && cursor.is_over(layout.bounds()) && cursor.is_over(*viewport) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::None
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
        if self.interactive_content && !self.content_disabled {
            self.content.as_widget_mut().overlay(
                &mut tree.children[0],
                layout.child(0),
                renderer,
                viewport,
                translation,
            )
        } else {
            None
        }
    }
}
impl<'a, Message: Clone + 'a> From<Button<'a, Message>> for Element<'a, Message> {
    fn from(value: Button<'a, Message>) -> Self {
        Self::new(value)
    }
}

// Disabled compound controls remain discoverable by their text, but their
// descendants must not enter Tab traversal or receive native editing operations.
struct Passive<'a>(&'a mut dyn Operation);
impl Operation for Passive<'_> {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        self.0.traverse(&mut |op| visit(&mut Passive(op)));
    }
    fn container(&mut self, id: Option<&iced::widget::Id>, bounds: Rectangle) {
        self.0.container(id, bounds);
    }
    fn text(&mut self, id: Option<&iced::widget::Id>, bounds: Rectangle, text: &str) {
        self.0.text(id, bounds, text);
    }
}
