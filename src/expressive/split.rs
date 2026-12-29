//! Sizes and interaction geometry shared by the two split button targets.
use crate::{Button, ButtonSize, ButtonVariant, Element, MenuItem, ShapeScale, TargetSize};
use iced::{Alignment, Color, Rectangle, Renderer, advanced::svg, widget};
use std::{cell::Cell, rc::Rc};

/// A configurable Expressive split button. The leading and menu actions
/// have separate Tab stops. Use [`crate::split_button`] for the original layout.
pub struct SplitButton<'a, Message> {
    label: widget::text::Fragment<'a>,
    icon: Option<Element<'a, Message>>,
    action: Message,
    items: Vec<MenuItem<'a, Message>>,
    size: ButtonSize,
    variant: ButtonVariant,
    typography: crate::Typography,
    target: TargetSize,
    action_disabled: bool,
    menu_disabled: bool,
}

impl<'a, Message> SplitButton<'a, Message> {
    /// Start with a small, filled action and a menu of related choices.
    pub fn new(
        label: impl widget::text::IntoFragment<'a>,
        action: Message,
        items: impl IntoIterator<Item = MenuItem<'a, Message>>,
    ) -> Self {
        Self {
            label: label.into_fragment(),
            icon: None,
            action,
            items: items.into_iter().collect(),
            size: ButtonSize::Small,
            variant: ButtonVariant::Filled,
            typography: Default::default(),
            target: TargetSize::Touch,
            action_disabled: false,
            menu_disabled: false,
        }
    }
    /// Passive leading artwork. Use an empty label for an icon-only action.
    pub fn leading(mut self, icon: impl Into<Element<'a, Message>>) -> Self {
        self.icon = Some(icon.into());
        self
    }
    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }
    /// Both halves share the common button palette, including the open state.
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }
    pub fn action_disabled(mut self, disabled: bool) -> Self {
        self.action_disabled = disabled;
        self
    }
    /// An empty menu is always disabled.
    pub fn menu_disabled(mut self, disabled: bool) -> Self {
        self.menu_disabled = disabled;
        self
    }
    pub fn target_size(mut self, target: TargetSize) -> Self {
        self.target = target;
        self
    }
    pub fn with_typography(mut self, typography: crate::Typography) -> Self {
        self.typography = typography;
        self
    }
}

impl<'a, Message: Clone + 'a> From<SplitButton<'a, Message>> for Element<'a, Message> {
    fn from(value: SplitButton<'a, Message>) -> Self {
        use ButtonSize::*;
        let size = value.size;
        let (left, right, trailing) = match size {
            ExtraSmall => (12., 10., 48.),
            Small => (16., 12., 48.),
            Medium => (24., 24., 56.),
            Large => (48., 48., 96.),
            ExtraLarge => (64., 64., 136.),
        };
        let mut content = widget::Row::new().align_y(Alignment::Center).spacing(8);
        if let Some(icon) = value.icon {
            content = content.push(
                widget::container(icon)
                    .center_x(size.icon_size())
                    .center_y(size.icon_size()),
            );
        }
        let mut height = size.height();
        if !value.label.is_empty() {
            height = height.max(value.typography.style(size.label()).line_height);
            content = content.push(
                value
                    .typography
                    .text(value.label, size.label())
                    .wrapping(widget::text::Wrapping::None),
            );
        }
        let leading = Button::new(content)
            .variant(value.variant)
            .size(size)
            .height(height)
            .padding(iced::Padding::ZERO.left(left).right(right))
            .minimum_width(value.target.minimum())
            .target_size(value.target)
            .split_side(Side::Leading(trailing))
            .on_press(value.action)
            .disabled(value.action_disabled);
        let open = Rc::new(Cell::new(false));
        let disabled = value.menu_disabled || value.items.is_empty();
        let toggle = Button::new(widget::space())
            .variant(value.variant)
            .size(size)
            .height(height)
            .width(trailing)
            .padding(0)
            .target_size(value.target)
            .split_side(Side::Trailing(open.clone()))
            .on_press(())
            .disabled(disabled);
        let menu =
            crate::menu::action_menu(toggle, value.items, value.typography, open, Some(height))
                .disabled(disabled);
        widget::row![leading, menu]
            .spacing(2)
            .align_y(Alignment::Center)
            .into()
    }
}

pub(crate) enum Side {
    Leading(f32),
    Trailing(Rc<Cell<bool>>),
}

impl Side {
    pub(crate) fn open(&self) -> bool {
        matches!(self, Self::Trailing(open) if open.get())
    }

    pub(crate) fn radius(
        &self,
        size: ButtonSize,
        shapes: crate::ShapeScheme,
        bounds: Rectangle,
        interaction: f32,
        open: f32,
    ) -> iced::border::Radius {
        use ButtonSize::*;
        use ShapeScale as Shape;
        let (rest, active) = match size {
            ExtraSmall => (Shape::ExtraSmall, Shape::Small),
            Small | Medium => (Shape::ExtraSmall, Shape::Medium),
            Large => (Shape::Small, Shape::LargeIncreased),
            ExtraLarge => (Shape::Medium, Shape::LargeIncreased),
        };
        let outer = bounds.height.min(bounds.width) / 2.;
        let rest = shapes.radius(rest);
        let inner = rest + (shapes.radius(active) - rest) * interaction;
        let inner = (inner + (outer - inner) * open).clamp(0., outer);
        let (left, right) = match self {
            Self::Leading(_) => (outer, inner),
            Self::Trailing(_) => (inner, outer),
        };
        iced::border::Radius {
            top_left: left,
            top_right: right,
            bottom_left: left,
            bottom_right: right,
        }
    }
}

pub(crate) fn arrow(
    renderer: &mut Renderer,
    size: ButtonSize,
    bounds: Rectangle,
    foreground: Color,
    open: f32,
    clip: Rectangle,
) {
    use ButtonSize::*;
    use svg::Renderer as _;
    let (side, offset): (f32, f32) = match size {
        ExtraSmall | Small => (22., 1.),
        Medium => (26., 2.),
        Large => (38., 3.),
        ExtraLarge => (50., 6.),
    };
    let side = side.min(bounds.width).min(bounds.height);
    // Rotate in the SVG view box. Renderer-level rotation in iced 0.14
    // can displace a translated icon on Tiny Skia. Keep the cache bounded.
    use std::sync::OnceLock;
    static ARROWS: [OnceLock<svg::Handle>; 181] = [const { OnceLock::new() }; 181];
    let degrees = (180. * open).round() as usize;
    let handle = ARROWS[degrees].get_or_init(|| svg::Handle::from_memory(
        format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path transform="rotate({degrees} 12 12)" d="m6 9 6 6 6-6" stroke="black" stroke-width="2" fill="none" stroke-linejoin="round" stroke-linecap="round"/></svg>"#).into_bytes()));
    let arrow = crate::icon::tinted(handle.clone(), foreground);
    renderer.draw_svg(
        arrow,
        Rectangle {
            x: bounds.center_x() - side / 2. - offset * (1. - open),
            y: bounds.center_y() - side / 2.,
            width: side,
            height: side,
        },
        clip,
    );
}
