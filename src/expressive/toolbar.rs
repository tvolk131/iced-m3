//! Custom toolbar slots and adaptive action overflow.
use crate::{Element, MenuItem, Recipe, ShapeScale, TargetSize, Theme, focus};
use iced::{
    Color, Length, Renderer, Size,
    advanced::{
        Layout, Widget, layout,
        widget::{Operation, Tree, tree},
    },
    widget,
};
use std::{cell::Cell, rc::Rc};

#[derive(Clone, Copy, Default)]
struct Style {
    floating: bool,
    vertical: bool,
    vibrant: bool,
    recipe: Recipe,
}
impl Style {
    fn colors(self, theme: &Theme) -> (Color, Color) {
        let c = theme.colors;
        if self.vibrant {
            (c.primary_container, c.on_primary_container)
        } else {
            (c.surface_container, c.on_surface_variant)
        }
    }
    fn width(self) -> Length {
        if self.floating || self.vertical {
            Length::Shrink
        } else {
            Length::Fill
        }
    }
    fn inset(self) -> f32 {
        if self.recipe == Recipe::Baseline {
            12.
        } else if self.floating {
            8.
        } else {
            16.
        }
    }
    fn surface<'a, Message: 'a>(
        self,
        items: Vec<Element<'a, Message>>,
        gap: f32,
    ) -> Element<'a, Message> {
        let items: Element<'a, Message> = if self.vertical {
            widget::Column::with_children(items)
                .spacing(gap)
                .align_x(if self.recipe == Recipe::Baseline {
                    iced::Alignment::Start
                } else {
                    iced::Alignment::Center
                })
                .into()
        } else {
            widget::Row::with_children(items)
                .spacing(gap)
                .align_y(iced::Alignment::Center)
                .into()
        };
        let mut bar = widget::container(items).width(self.width());
        let radius = if !self.floating {
            ShapeScale::None
        } else if self.recipe == Recipe::Expressive {
            ShapeScale::Full
        } else {
            ShapeScale::ExtraLargeIncreased
        };
        bar = if self.recipe == Recipe::Baseline {
            bar.padding(12)
        } else if self.vertical {
            bar.padding([self.inset(), 0.]).center_x(64)
        } else {
            bar.padding([0., self.inset()]).center_y(64)
        };
        crate::elevation::themed(
            bar.style(move |theme: &Theme| {
                let (background, foreground) = self.colors(theme);
                widget::container::Style {
                    background: Some(background.into()),
                    text_color: self.vibrant.then_some(foreground),
                    border: iced::Border {
                        radius: theme.shapes.corners(radius),
                        ..Default::default()
                    },
                    ..Default::default()
                }
            }),
            if self.floating { 3. } else { 0. },
            radius,
        )
    }
}

enum Content<'a, Message> {
    Slots(Vec<Element<'a, Message>>),
    Actions(Box<dyn FnOnce(Style) -> Element<'a, Message> + 'a>),
}

/// See the [rendered examples](crate::guide::components::toolbar).
pub struct Toolbar<'a, Message> {
    content: Content<'a, Message>,
    style: Style,
}

pub(super) fn slots<'a, Message>(
    items: impl IntoIterator<Item = Element<'a, Message>>,
) -> Toolbar<'a, Message> {
    Toolbar {
        content: Content::Slots(items.into_iter().collect()),
        style: Style::default(),
    }
}

impl<Message> Toolbar<'_, Message> {
    pub fn recipe(mut self, recipe: Recipe) -> Self {
        self.style.recipe = recipe;
        self
    }
    pub fn floating(mut self, floating: bool) -> Self {
        self.style.floating = floating;
        self
    }
    pub fn vertical(mut self, vertical: bool) -> Self {
        self.style.vertical = vertical;
        self
    }
    /// Use primary container and on-primary-container roles. Custom controls
    /// keep their own palette.
    pub fn vibrant(mut self, vibrant: bool) -> Self {
        self.style.vibrant = vibrant;
        self
    }
}
impl<'a, Message: 'a> From<Toolbar<'a, Message>> for Element<'a, Message> {
    fn from(toolbar: Toolbar<'a, Message>) -> Self {
        let style = toolbar.style;
        focus::group(match toolbar.content {
            Content::Slots(items) => style.surface(
                items,
                if style.recipe == Recipe::Baseline {
                    8.
                } else {
                    4.
                },
            ),
            Content::Actions(build) => build(style),
        })
    }
}

/// An icon action with a text label for the overflow menu.
pub struct ToolbarAction<'a, Message> {
    label: String,
    key: Option<String>,
    icon: Box<dyn Fn() -> Element<'a, Message> + 'a>,
    message: Message,
    disabled: bool,
    selected: bool,
}
impl<'a, Message> ToolbarAction<'a, Message> {
    /// Supply a passive 24px icon such as [`crate::icon()`].
    pub fn new(
        label: impl Into<String>,
        icon: impl Clone + Into<Element<'a, Message>> + 'a,
        message: Message,
    ) -> Self {
        Self {
            label: label.into(),
            key: None,
            icon: Box::new(move || icon.clone().into()),
            message,
            disabled: false,
            selected: false,
        }
    }
    /// Identify this action across rebuilds even when labels are reused.
    pub fn key(mut self, key: impl ToString) -> Self {
        self.key = Some(key.to_string());
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
}
/// A 64px toolbar of icon actions. Place higher priority actions first.
/// Trailing actions move into a menu as the available width (or height for
/// a vertical bar) shrinks. A single available slot holds the menu itself.
pub fn action_toolbar<'a, Message: Clone + 'a>(
    actions: impl IntoIterator<Item = ToolbarAction<'a, Message>>,
) -> Toolbar<'a, Message> {
    adaptive(actions, Default::default())
}
pub(crate) fn adaptive<'a, Message: Clone + 'a>(
    actions: impl IntoIterator<Item = ToolbarAction<'a, Message>>,
    typography: crate::Typography,
) -> Toolbar<'a, Message> {
    let actions = actions.into_iter().collect();
    Toolbar {
        style: Style {
            recipe: Recipe::Expressive,
            ..Default::default()
        },
        content: Content::Actions(Box::new(move |style| {
            Element::new(Adaptive {
                style,
                typography,
                actions,
                plan: None,
                expanded: Rc::new(Cell::new(false)),
                content: widget::space().into(),
            })
        })),
    }
}

struct Adaptive<'a, Message> {
    actions: Vec<ToolbarAction<'a, Message>>,
    style: Style,
    typography: crate::Typography,
    plan: Option<Plan>,
    expanded: Rc<Cell<bool>>,
    content: Element<'a, Message>,
}
#[derive(Debug, Clone, Copy, PartialEq)]
struct Plan {
    visible: usize,
    overflow: bool,
    gap: f32,
}
impl Plan {
    fn new(style: Style, length: f32, count: usize) -> Self {
        const TARGET: f32 = 48.;
        const MIN_GAP: f32 = 4.;
        let available = (length - 2. * style.inset()).max(0.);
        let capacity = ((available + MIN_GAP) / (TARGET + MIN_GAP)).floor() as usize;
        let slots = capacity.max(1).min(count);
        let overflow = count > slots;
        let gap = if slots > 1 && !style.floating {
            ((available - slots as f32 * TARGET) / (slots - 1) as f32).clamp(MIN_GAP, 32.)
        } else {
            MIN_GAP
        };
        Self {
            visible: slots - usize::from(overflow),
            overflow,
            gap,
        }
    }
}
impl<'a, Message: Clone + 'a> Adaptive<'a, Message> {
    fn build(&self, plan: Plan) -> Element<'a, Message> {
        let style = self.style;
        use crate::menu::identity::{Identity, duplicates};
        let duplicate = duplicates(self.actions.iter().map(|a| a.label.as_str()));
        let mut items: Vec<_> = self.actions[..plan.visible]
            .iter()
            .map(|action| {
                let selected = action.selected;
                let button = crate::icon_button((action.icon)())
                    .target_size(TargetSize::Touch)
                    .palette(move |theme| {
                        let c = theme.colors;
                        if selected && style.vibrant {
                            (c.surface_container, c.on_surface)
                        } else if selected {
                            (c.secondary_container, c.on_secondary_container)
                        } else {
                            (Color::TRANSPARENT, style.colors(theme).1)
                        }
                    })
                    .on_press(action.message.clone())
                    .disabled(action.disabled);
                Identity::new(
                    &action.label,
                    action.key.as_deref(),
                    duplicate.contains(action.label.as_str()),
                )
                .guard(button)
            })
            .collect();
        if plan.overflow {
            let hidden = &self.actions[plan.visible..];
            let disabled = hidden.iter().all(|action| action.disabled);
            let choices = hidden.iter().map(|action| {
                let mut item = MenuItem::new(&action.label, action.message.clone())
                    .leading((action.icon)())
                    .selected(action.selected)
                    .disabled(action.disabled);
                item.key.clone_from(&action.key);
                item
            });
            static MORE: std::sync::OnceLock<iced::advanced::svg::Handle> =
                std::sync::OnceLock::new();
            let handle = MORE.get_or_init(|| iced::advanced::svg::Handle::from_memory(
                br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><circle cx="5" cy="12" r="2"/><circle cx="12" cy="12" r="2"/><circle cx="19" cy="12" r="2"/></svg>"#.as_slice()));
            let trigger = crate::icon_button(crate::icon(handle.clone()))
                .target_size(TargetSize::Touch)
                .palette(move |theme| (Color::TRANSPARENT, style.colors(theme).1))
                .on_press(())
                .disabled(disabled);
            items.push(
                crate::menu::action_menu(
                    trigger,
                    choices,
                    self.typography.clone(),
                    self.expanded.clone(),
                    None,
                )
                .disabled(disabled)
                .into(),
            );
        }
        style.surface(items, plan.gap)
    }
}

#[derive(Default)]
struct State {
    focused: Option<usize>,
    // A capacity change can replace a button with a menu at the same index.
    arrangement: Option<(usize, bool, bool)>,
}
impl<'a, Message: Clone + 'a> Widget<Message, Theme, Renderer> for Adaptive<'a, Message> {
    crate::widget_delegate::delegate!(
        Message,
        content,
        [children, update, draw, mouse_interaction, overlay]
    );
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }
    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }
    fn size(&self) -> Size<Length> {
        Size::new(self.style.width(), Length::Shrink)
    }
    // Delay diff until layout knows which actions fit.
    fn diff(&self, _: &mut Tree) {}
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let state = tree.state.downcast_mut::<State>();
        let length = if self.style.vertical {
            limits.max().height
        } else {
            limits.max().width
        };
        let plan = Plan::new(self.style, length, self.actions.len());
        let arrangement = (plan.visible, plan.overflow, self.style.vertical);
        let changed = state.arrangement != Some(arrangement);
        let rebuilt = self.plan != Some(plan);
        if rebuilt {
            self.content = self.build(plan);
            self.plan = Some(plan);
        }
        let child = &mut tree.children[0];
        if changed {
            self.expanded.set(false);
            *child = Tree::new(&self.content);
            state.arrangement = Some(arrangement);
        } else if rebuilt {
            child.diff(&self.content);
        }
        let node = self.content.as_widget_mut().layout(child, renderer, limits);
        if changed && let Some(index) = state.focused {
            let enabled = self.actions[..plan.visible]
                .iter()
                .filter(|a| !a.disabled)
                .count()
                + usize::from(
                    plan.overflow && self.actions[plan.visible..].iter().any(|a| !a.disabled),
                );
            if enabled > 0 {
                focus::select(
                    &mut self.content,
                    child,
                    Layout::new(&node),
                    renderer,
                    index.min(enabled - 1),
                );
            }
        }
        node
    }
    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        op: &mut dyn Operation,
    ) {
        let child = &mut tree.children[0];
        self.content
            .as_widget_mut()
            .operate(child, layout, renderer, op);
        let index = focus::focused_index(&mut self.content, child, layout, renderer);
        // A popup hides its trigger from focus traversal. Keep its position
        // so enlarging the toolbar can hand focus to the first revealed action.
        if !self.expanded.get() || index.is_some() {
            tree.state.downcast_mut::<State>().focused = index;
        }
    }
}
