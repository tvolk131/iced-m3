//! Single and range sliders with a shared value scale and interaction model.
//! Use [`Recipe::Expressive`] for the current tracks and narrow handles.
mod baseline;
mod expressive;
mod geometry;
mod input;
mod labels;
mod scale;

use crate::{
    Element, RangeSlider, Recipe, Theme, TypeScale, motion::Transition, theme::alpha, tokens,
};
use geometry::Axis;
use iced::advanced::{
    Clipboard, Layout, Shell, Widget, layout, renderer,
    widget::{Operation, Tree, tree},
};
use iced::{Border, Event, Length, Point, Rectangle, Renderer, Size, mouse, window};
use scale::Scale;
use std::{
    cell::{Cell, OnceCell},
    ops::RangeInclusive,
};

/// Expressive track and handle dimensions in logical pixels.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum SliderSize {
    #[default]
    ExtraSmall,
    Small,
    Medium,
    Large,
    ExtraLarge,
}

impl SliderSize {
    pub const fn track_height(self) -> f32 {
        match self {
            Self::ExtraSmall => 16.,
            Self::Small => 24.,
            Self::Medium => 40.,
            Self::Large => 56.,
            Self::ExtraLarge => 96.,
        }
    }
    pub const fn handle_height(self) -> f32 {
        match self {
            Self::ExtraSmall | Self::Small => 44.,
            _ => self.track_height() + 12.,
        }
    }
    /// Space for a passive inset icon in a standard single slider.
    pub const fn icon_size(self) -> Option<f32> {
        match self {
            Self::ExtraSmall | Self::Small => None,
            Self::Medium | Self::Large => Some(24.),
            Self::ExtraLarge => Some(32.),
        }
    }
}

/// A controlled slider. See the [rendered examples](crate::guide::components::slider).
pub struct Slider<'a, Message> {
    inner: Control<'a, Message, 1>,
}

/// Values are clamped to the range. Invalid or empty ranges are inert.
#[cfg_attr(iced_m3_doc_media, doc = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/generated/slider-primary.md")))]
pub fn slider<'a, Message>(range: RangeInclusive<f32>, value: f32) -> Slider<'a, Message> {
    Slider {
        inner: Control::new(range, [value]),
    }
}

impl<'a, Message> Slider<'a, Message> {
    pub fn on_change(mut self, handler: impl Fn(f32) -> Message + 'a) -> Self {
        self.inner.on_change = Some(Box::new(move |[value]| handler(value)));
        self
    }
    /// Override the bubble text, for example `"80%"`.
    pub fn value_label(mut self, label: impl Into<String>) -> Self {
        self.inner.labels = Some([label.into()]);
        self.labeled(true)
    }
    /// Fill outward from the midpoint. Use a symmetric range to center zero.
    /// This selects Expressive geometry unless the recipe is explicitly baseline.
    pub fn centered(mut self, centered: bool) -> Self {
        self.inner.centered = centered;
        self
    }
    /// Place passive artwork at the start of the active track, or on the
    /// inactive side when space is tight. Defaults to Medium. Explicit XS/S
    /// sizes, centered sliders and the baseline recipe omit the icon.
    pub fn inset_icon(mut self, icon: impl Into<Element<'a, Message>>) -> Self {
        self.inner.icon = Some(icon.into());
        self
    }
}

pub(crate) struct Control<'a, Message, const N: usize> {
    scale: Scale,
    values: [f32; N],
    pub(crate) on_change: Option<Box<dyn Fn([f32; N]) -> Message + 'a>>,
    on_release: Option<Message>,
    disabled: bool,
    typography: crate::Typography,
    factory: Recipe,
    recipe: Option<Recipe>,
    size: Option<SliderSize>,
    vertical: bool,
    centered: bool,
    width: Option<Length>,
    height: Length,
    labeled: bool,
    pub(crate) labels: Option<[String; N]>,
    bubbles: OnceCell<[Element<'a, Message>; N]>,
    icon: Option<Element<'a, Message>>,
}

impl<'a, Message, const N: usize> Control<'a, Message, N> {
    pub(crate) fn new(range: RangeInclusive<f32>, values: [f32; N]) -> Self {
        Self {
            scale: Scale {
                range,
                step: None,
                ticks: false,
            },
            values,
            on_change: None,
            on_release: None,
            disabled: false,
            typography: crate::Typography::default(),
            factory: Recipe::Baseline,
            recipe: None,
            size: None,
            vertical: false,
            centered: false,
            width: None,
            height: Length::Shrink,
            labeled: false,
            labels: None,
            bubbles: OnceCell::new(),
            icon: None,
        }
    }
    fn enabled(&self) -> bool {
        !self.disabled && self.scale.valid() && self.on_change.is_some()
    }
    fn expressive(&self) -> bool {
        self.recipe.map_or_else(
            || {
                self.factory == Recipe::Expressive
                    || self.size.is_some()
                    || self.vertical
                    || self.centered
                    || self.icon.is_some()
            },
            |recipe| recipe == Recipe::Expressive,
        )
    }
    fn vertical(&self) -> bool {
        self.vertical && self.expressive()
    }
    fn slider_size(&self) -> SliderSize {
        self.size
            .unwrap_or(if self.icon.is_some() && !self.centered {
                SliderSize::Medium
            } else {
                SliderSize::ExtraSmall
            })
    }
    fn icon_size(&self) -> Option<f32> {
        if self.expressive() && !self.centered && self.icon.is_some() {
            self.slider_size().icon_size()
        } else {
            None
        }
    }
    fn values(&self) -> [f32; N] {
        let mut values = self.values.map(|v| self.scale.snap(v));
        if N == 2 && values[0] > values[1] {
            values.swap(0, 1);
        }
        values
    }
}

// Both builders retain their original public types and implement Widget
// directly. The const handle count also keeps their retained tree tags distinct.
macro_rules! slider_impl {
    ($name:ident, $count:literal) => {
        impl<'a, Message> $name<'a, Message> {
            pub(crate) fn with_factory(mut self, factory: &crate::Widgets) -> Self {
                self.inner.typography = factory.typography.clone();
                self.inner.factory = factory.recipe;
                self
            }
            /// Choose the layout independently of the theme's motion scheme.
            /// An explicit recipe wins over the widget factory and size hints.
            pub fn recipe(mut self, recipe: Recipe) -> Self {
                self.inner.recipe = Some(recipe);
                self
            }
            /// Choose an Expressive track and handle size. The default Expressive
            /// size is ExtraSmall unless an inset icon needs a larger track.
            pub fn size(mut self, size: SliderSize) -> Self {
                self.inner.size = Some(size);
                self
            }
            /// Show an Expressive slider increasing from bottom to top.
            /// Prefer horizontal ranges when possible.
            pub fn vertical(mut self, vertical: bool) -> Self {
                self.inner.vertical = vertical;
                self
            }
            /// Set the height of a vertical slider (160px at natural size).
            pub fn height(mut self, height: impl Into<Length>) -> Self {
                self.inner.height = height.into();
                self
            }
            /// Set the total width, including a vertical slider's label space.
            pub fn width(mut self, width: impl Into<Length>) -> Self {
                self.inner.width = Some(width.into());
                self
            }
            /// Sent once after the final value message of a completed gesture.
            pub fn on_release(mut self, message: Message) -> Self {
                self.inner.on_release = Some(message);
                self
            }
            /// Disable interaction without discarding the handler.
            pub fn disabled(mut self, disabled: bool) -> Self {
                self.inner.disabled = disabled;
                self
            }
            /// Snap from the minimum. Both endpoints remain reachable.
            /// Choose a step large enough to produce distinct `f32` values
            /// across the range. Smaller steps can leave an arrow key unchanged.
            pub fn step(mut self, step: f32) -> Self {
                self.inner.scale.step = (step.is_finite() && step > 0.0).then_some(step);
                self
            }
            /// Show discrete stops when the step spacing permits.
            pub fn ticks(mut self, ticks: bool) -> Self {
                self.inner.scale.ticks = ticks;
                self
            }
            /// Reserve value indicator space. Expressive sliders show the active
            /// value on press or keyboard focus. Baseline sliders also show values
            /// on hover and display both ends of a focused or dragged range.
            /// Automatic labels use the minimum and step to determine precision.
            /// Continuous values display up to two decimal places.
            pub fn labeled(mut self, labeled: bool) -> Self {
                self.inner.labeled = labeled;
                self
            }
        }

        impl<'a, Message: Clone + 'a> Widget<Message, Theme, Renderer> for $name<'a, Message> {
            fn tag(&self) -> tree::Tag {
                tree::Tag::of::<State<$count>>()
            }
            fn state(&self) -> tree::State {
                tree::State::new(State::<$count>::new(self.inner.vertical()))
            }
            fn children(&self) -> Vec<Tree> {
                self.inner.children()
            }
            fn diff(&self, tree: &mut Tree) {
                self.inner.diff(tree)
            }
            fn size(&self) -> Size<Length> {
                self.inner.dimensions()
            }
            fn layout(
                &mut self,
                tree: &mut Tree,
                renderer: &Renderer,
                limits: &layout::Limits,
            ) -> layout::Node {
                self.inner.layout(tree, renderer, limits)
            }
            fn operate(
                &mut self,
                tree: &mut Tree,
                layout: Layout<'_>,
                _: &Renderer,
                op: &mut dyn Operation,
            ) {
                self.inner.operate(tree, layout, op);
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
                self.inner
                    .update(tree, event, layout.bounds(), cursor, shell, viewport);
            }
            fn draw(
                &self,
                tree: &Tree,
                renderer: &mut Renderer,
                theme: &Theme,
                _: &renderer::Style,
                layout: Layout<'_>,
                cursor: mouse::Cursor,
                viewport: &Rectangle,
            ) {
                self.inner
                    .draw(tree, renderer, theme, layout, cursor, viewport);
            }
            fn mouse_interaction(
                &self,
                tree: &Tree,
                layout: Layout<'_>,
                cursor: mouse::Cursor,
                viewport: &Rectangle,
                _: &Renderer,
            ) -> mouse::Interaction {
                self.inner
                    .mouse_interaction(tree, layout.bounds(), cursor, viewport)
            }
        }
        impl<'a, Message: Clone + 'a> From<$name<'a, Message>> for Element<'a, Message> {
            fn from(slider: $name<'a, Message>) -> Self {
                Self::new(slider)
            }
        }
    };
}
slider_impl!(Slider, 1);
slider_impl!(RangeSlider, 2);

struct Handle {
    focus: crate::focus::Focus,
    hover: Transition,
    press: Transition,
    label: Transition,
    shadow: crate::elevation::Cache,
}

struct State<const N: usize> {
    handles: [Handle; N],
    vertical: bool,
    drag: Option<input::Drag<N>>,
    last_active: usize,
    space: Option<usize>,
    motion: Cell<tokens::Motion>,
}
impl<const N: usize> State<N> {
    fn new(vertical: bool) -> Self {
        Self {
            handles: std::array::from_fn(|_| Handle {
                focus: crate::focus::Focus::default(),
                hover: Transition::new(0.),
                press: Transition::new(0.),
                label: Transition::standard(0.),
                shadow: Default::default(),
            }),
            vertical,
            drag: None,
            last_active: N - 1,
            space: None,
            motion: Cell::new(tokens::Motion::default()),
        }
    }
    fn paint_order(&self) -> impl Iterator<Item = usize> {
        (0..N).map(|i| (self.last_active + i + 1) % N)
    }
}

struct View<'a, const N: usize> {
    axis: Axis,
    positions: &'a [f32; N],
    state: &'a State<N>,
    tree: &'a Tree,
    layout: Layout<'a>,
    cursor: mouse::Cursor,
    clip: Rectangle,
}

impl<'a, Message: 'a, const N: usize> Control<'a, Message, N> {
    fn draw(
        &self,
        tree: &Tree,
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
        let state = tree.state.downcast_ref::<State<N>>();
        state.motion.set(theme.effective_motion());
        let axis = self.axis(bounds);
        let positions = self.positions(axis);
        let view = View {
            axis,
            positions: &positions,
            state,
            tree,
            layout,
            cursor,
            clip,
        };
        renderer.with_layer(clip, |r| {
            if self.expressive() {
                self.draw_expressive(&view, r, theme);
            } else {
                self.draw_baseline(&view, r, theme);
            }
        });
    }
}
