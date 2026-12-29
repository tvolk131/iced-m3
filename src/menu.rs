//! Anchored action menus, context menus, and controlled dropdown selection.
pub use crate::anchored::Placement;
pub(crate) mod choices;
pub(crate) mod identity;
use crate::{
    Button, ButtonVariant, Element, Theme, TypeScale,
    anchored::{Anchored, PopupState, forward_shell},
    tokens, typography,
};
use iced::advanced::{
    Clipboard, Layout, Shell, Widget, layout, overlay, renderer,
    widget::{Operation, Tree, tree},
};
use iced::{
    Color, Event, Length, Rectangle, Renderer, Size, Vector, keyboard, mouse, widget, window,
};
use identity::Identity;

use std::{
    cell::Cell,
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};

#[derive(Clone, Copy)]
enum Separator {
    Divider,
    Gap,
}

#[derive(Clone, Copy, Default)]
struct MenuStyle {
    recipe: crate::Recipe,
    vibrant: bool,
    multi_select: bool,
}

pub struct MenuItem<'a, Message> {
    label: String,
    action: Option<Message>,
    pub(crate) key: Option<String>,
    shortcut: Option<String>,
    supporting: Option<String>,
    leading: Option<Element<'a, Message>>,
    selected: bool,
    destructive: bool,
    separator: Option<Separator>,
    children: Option<Vec<MenuItem<'a, Message>>>,
    disabled: bool,
}
impl<'a, Message> MenuItem<'a, Message> {
    pub fn new(label: impl Into<String>, action: Message) -> Self {
        Self {
            label: label.into(),
            action: Some(action),
            key: None,
            shortcut: None,
            supporting: None,
            leading: None,
            selected: false,
            destructive: false,
            separator: None,
            children: None,
            disabled: false,
        }
    }
    /// A cascading submenu. Right/Enter/Space open it; Left/Escape return.
    pub fn submenu(label: impl Into<String>, items: impl IntoIterator<Item = Self>) -> Self {
        let mut item = Self::separator();
        item.label = label.into();
        item.separator = None;
        item.children = Some(items.into_iter().collect());
        item
    }
    pub fn separator() -> Self {
        Self {
            label: String::new(),
            action: None,
            key: None,
            shortcut: None,
            supporting: None,
            leading: None,
            selected: false,
            destructive: false,
            separator: Some(Separator::Divider),
            children: None,
            disabled: false,
        }
    }
    /// Begin a new group after a gap, without a divider.
    pub fn group_break() -> Self {
        Self {
            separator: Some(Separator::Gap),
            ..Self::separator()
        }
    }
    pub fn supporting_text(mut self, text: impl Into<String>) -> Self {
        self.supporting = Some(text.into());
        self
    }
    /// Stable identity across view rebuilds. Supply a distinct key for
    /// dynamic actions that can share a label or change meaning in place.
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
    pub fn destructive(mut self, destructive: bool) -> Self {
        self.destructive = destructive;
        self
    }
    /// A visual hint only; the application owns shortcut bindings.
    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }
    /// Passive leading content such as a square icon.
    pub fn leading(mut self, content: impl Into<Element<'a, Message>>) -> Self {
        self.leading = Some(content.into());
        self
    }
}
#[derive(Clone)]
enum Trigger<Message> {
    Toggle,
    Forward(Message),
}

enum Anchor {
    Target,
    Field {
        inset: f32,
        height: f32,
    },
    Action {
        expanded: Rc<Cell<bool>>,
        visible_height: Option<f32>,
    },
}
impl Anchor {
    fn bounds(&self, target: Rectangle) -> Rectangle {
        match *self {
            Self::Field { inset, height } => Rectangle {
                y: target.y + inset,
                height,
                ..target
            },
            // Keep the menu gap relative to the painted split button even
            // when it has transparent strips for a larger touch target.
            Self::Action {
                visible_height: Some(height),
                ..
            } if height < target.height => Rectangle {
                y: target.center_y() - height / 2.,
                height,
                ..target
            },
            _ => target,
        }
    }
}

// Action menus can own arbitrary, non-cloneable children. Capture those
// items at construction so their lifetime and pinning requirements stay
// out of the Widget implementation. A select can recreate its plain rows.
enum RowSource<'a, Message> {
    Items(Box<dyn FnOnce(MenuStyle, &mut Vec<GroupBreak>) -> Element<'a, Message> + 'a>),
    Select(Box<dyn Fn() -> (Element<'a, Message>, Vec<String>) + 'a>),
}

/// See the [rendered examples](crate::guide::components::menu).
pub struct Menu<'a, Message> {
    trigger: Element<'a, Trigger<Message>>,
    content: Option<Element<'a, Message>>,
    source: Option<RowSource<'a, Message>>,
    style: MenuStyle,
    groups: Vec<GroupBreak>,
    width: f32,
    max_height: f32,
    placement: Placement,
    disabled: bool,
    context: bool,
    anchor: Anchor,
    item: bool,
    submenu: bool,
    active: usize,
    labels: Vec<String>,
    surface: (crate::ShapeScale, u8),
    plain_surface: bool,
    surface_high: bool,
    linear_focus: bool,
    close_when: Option<Box<dyn Fn(&Message) -> bool + 'a>>,
}
struct State {
    popup: PopupState,
    context_anchor: Option<Rectangle>,
    right_pressed: bool,
    parent: Option<Arc<AtomicU64>>,
    id: u64,
    hover_since: Option<Instant>,
}

impl Default for State {
    fn default() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        Self {
            popup: PopupState::default(),
            context_anchor: None,
            right_pressed: false,
            parent: None,
            id: NEXT.fetch_add(1, Ordering::Relaxed),
            hover_since: None,
        }
    }
}
/// Share the root dismissal signal and sibling selection through the widget tree.
pub(crate) fn link<Message>(
    content: &mut Element<'_, Message>,
    tree: &mut Tree,
    layout: Layout<'_>,
    renderer: &Renderer,
    parent: &PopupState,
) {
    struct Link {
        signal: Arc<AtomicU64>,
        child: Arc<AtomicU64>,
        ancestors: Vec<Rectangle>,
        pointer: Arc<std::sync::Mutex<crate::anchored::PointerIntent>>,
    }
    impl Operation for Link {
        fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
            visit(self);
        }
        fn custom(&mut self, _: Option<&widget::Id>, _: Rectangle, state: &mut dyn std::any::Any) {
            if let Some(state) = state.downcast_mut::<State>() {
                if !Arc::ptr_eq(&state.popup.signal, &self.signal) {
                    state.popup.signal = self.signal.clone();
                    state.popup.generation = self.signal.load(Ordering::Relaxed);
                }
                state.popup.ancestors = self.ancestors.clone();
                state.parent = Some(self.child.clone());
                state.popup.parent_pointer = Some(self.pointer.clone());
            }
        }
    }
    let mut ancestors = parent.ancestors.clone();
    ancestors.push(layout.bounds());
    content.as_widget_mut().operate(
        tree,
        layout,
        renderer,
        &mut Link {
            signal: parent.signal.clone(),
            child: parent.child.clone(),
            ancestors,
            pointer: parent.pointer.clone(),
        },
    );
}

#[cfg_attr(iced_m3_doc_media, doc = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/generated/menu-primary.md")))]
pub fn menu<'a, Message: Clone + 'a>(
    label: impl widget::text::IntoFragment<'a>,
    items: impl IntoIterator<Item = MenuItem<'a, Message>>,
) -> Menu<'a, Message> {
    menu_button(typography(label, TypeScale::LabelLarge), items)
}
/// An action menu with passive custom trigger content.
/// See the [component showcase](crate::guide::components::menu) for rendered family examples.
pub fn menu_button<'a, Message: Clone + 'a>(
    content: impl Into<Element<'a, Message>>,
    items: impl IntoIterator<Item = MenuItem<'a, Message>>,
) -> Menu<'a, Message> {
    menu_button_with_typography(content, items, crate::Typography::default())
}
pub(crate) fn menu_button_with_typography<'a, Message: Clone + 'a>(
    content: impl Into<Element<'a, Message>>,
    items: impl IntoIterator<Item = MenuItem<'a, Message>>,
    typography: crate::Typography,
) -> Menu<'a, Message> {
    let content = widget::row![content.into(), Element::new(DropArrow)]
        .spacing(12)
        .align_y(iced::Alignment::Center);
    let content: Element<'a, Message> = content.into();
    let trigger = Button::new(content.map(Trigger::Forward))
        .variant(ButtonVariant::Outlined)
        .on_press(Trigger::Toggle);
    // The content cannot publish input messages inside Button; map its type to the trigger enum.
    build(trigger.into(), items, false, typography)
}
/// Right-click a normal interactive region to open its contextual actions.
/// See the [component showcase](crate::guide::components::menu) for rendered family examples.
pub fn context_menu<'a, Message: Clone + 'a>(
    content: impl Into<Element<'a, Message>>,
    items: impl IntoIterator<Item = MenuItem<'a, Message>>,
) -> Menu<'a, Message> {
    context_menu_with_typography(content, items, crate::Typography::default())
}
pub(crate) fn context_menu_with_typography<'a, Message: Clone + 'a>(
    content: impl Into<Element<'a, Message>>,
    items: impl IntoIterator<Item = MenuItem<'a, Message>>,
    typography: crate::Typography,
) -> Menu<'a, Message> {
    build(
        content.into().map(Trigger::Forward),
        items,
        true,
        typography,
    )
}
fn build<'a, Message: Clone + 'a>(
    trigger: Element<'a, Trigger<Message>>,
    items: impl IntoIterator<Item = MenuItem<'a, Message>>,
    context: bool,
    typography: crate::Typography,
) -> Menu<'a, Message> {
    let items: Vec<_> = items.into_iter().collect();
    let labels = items
        .iter()
        .filter(|i| {
            i.separator.is_none() && !i.disabled && (i.action.is_some() || i.children.is_some())
        })
        .map(|i| i.label.trim().to_lowercase())
        .collect();
    let active = items
        .iter()
        .filter(|i| {
            i.separator.is_none() && !i.disabled && (i.action.is_some() || i.children.is_some())
        })
        .position(|i| i.selected)
        .unwrap_or(0);
    let mut menu = base(trigger, context);
    menu.labels = labels;
    menu.active = active;
    if items.is_empty() {
        menu.content = Some(widget::space().into());
    } else {
        menu.source = Some(RowSource::Items(Box::new(move |style, groups| {
            rows(items, typography, style, groups)
        })));
    }
    menu
}

fn base<'a, Message>(trigger: Element<'a, Trigger<Message>>, context: bool) -> Menu<'a, Message> {
    Menu {
        trigger,
        content: None,
        source: None,
        style: MenuStyle::default(),
        groups: Vec::new(),
        width: tokens::size::MENU_WIDTH,
        max_height: 360.0,
        placement: Placement::BottomStart,
        disabled: false,
        context,
        anchor: Anchor::Target,
        item: false,
        submenu: false,
        active: 0,
        labels: Vec::new(),
        surface: (crate::ShapeScale::ExtraSmall, 2),
        plain_surface: true,
        surface_high: false,
        linear_focus: false,
        close_when: None,
    }
}

pub(crate) struct GroupBreak {
    index: usize,
    shadow: crate::elevation::Cache,
}

/// The view is a padded scrollable containing one column. Keep the interactive
/// tree intact even when a short viewport needs a continuous scrolling surface.
pub(crate) fn group_surfaces<'a>(
    content: Layout<'_>,
    groups: &'a [GroupBreak],
    last_shadow: &'a crate::elevation::Cache,
    mut paint: impl FnMut(Rectangle, &'a crate::elevation::Cache),
) {
    let mut area = content.bounds();
    if !groups.is_empty() {
        let scroll = content.child(0);
        let rows = scroll.child(0);
        if rows.bounds().height <= scroll.bounds().height {
            let bottom = area.y + area.height;
            for group in groups {
                // 6px spacer + 2px row spacing on each side. Each group keeps
                // 4px of its own padding, leaving a 2px gap between surfaces.
                let split = rows.child(group.index).bounds().center_y();
                area.height = split - 1. - area.y;
                paint(area, &group.shadow);
                area.y = split + 1.;
            }
            area.height = bottom - area.y;
        }
    }
    paint(area, last_shadow);
}

fn rows<'a, Message: Clone + 'a>(
    items: Vec<MenuItem<'a, Message>>,
    typography: crate::Typography,
    style: MenuStyle,
    groups: &mut Vec<GroupBreak>,
) -> Element<'a, Message> {
    use crate::ShapeScale;
    let expressive = style.recipe == crate::Recipe::Expressive;
    let count = items.iter().filter(|i| i.separator.is_none()).count();
    let mut index = 0;
    let mut first = true;
    let duplicate = identity::duplicates(items.iter().map(|item| item.label.as_str()));
    let identities: Vec<_> = items
        .iter()
        .map(|item| {
            Identity::new(
                &item.label,
                item.key.as_deref(),
                duplicate.contains(item.label.as_str()),
            )
        })
        .collect();
    let mut items = items.into_iter().zip(identities).enumerate().peekable();
    let rows = widget::Column::with_children(std::iter::from_fn(|| {
        let (position, (item, identity)) = items.next()?;
        if let Some(separator) = item.separator {
            if expressive
                && !first
                && matches!(separator, Separator::Gap)
                && items
                    .peek()
                    .is_some_and(|(_, (next, _))| next.separator.is_none())
            {
                groups.push(GroupBreak {
                    index: position,
                    shadow: Default::default(),
                });
            }
            first = true;
            return Some(match separator {
                Separator::Gap => widget::space()
                    .height(if expressive { 6 } else { 8 })
                    .into(),
                Separator::Divider => widget::container(crate::divider()).padding([8, 0]).into(),
            });
        }
        let last = items
            .peek()
            .is_none_or(|(_, (next, _))| next.separator.is_some());
        let selected = item.selected;
        let destructive = item.destructive;
        let submenu = item.children.is_some();
        let mut row = widget::Row::new()
            .spacing(12)
            .align_y(iced::Alignment::Center);
        if let Some(leading) = item.leading {
            let size = if expressive { 20 } else { 24 };
            row = row.push(widget::container(leading).center_x(size).center_y(size));
        }
        let mut label = widget::column![typography.text(item.label, TypeScale::BodyLarge)]
            .spacing(2)
            .width(Length::Fill);
        if let Some(supporting) = item.supporting {
            label = label.push(typography.text(
                supporting,
                if expressive {
                    TypeScale::BodyMedium
                } else {
                    TypeScale::BodySmall
                },
            ));
        }
        row = row.push(label);
        if let Some(shortcut) = item.shortcut {
            row = row.push(typography.text(
                shortcut,
                if expressive {
                    TypeScale::LabelSmall
                } else {
                    TypeScale::BodySmall
                },
            ));
        }
        if submenu {
            row = row.push(Element::new(crate::glyph::Glyph::Next));
        } else if expressive && selected {
            row = row.push(Element::new(crate::glyph::Glyph::Check));
        }
        let row: Element<'a, Message> = row.into();
        let trigger = row_button(
            row.map(Trigger::Forward),
            style,
            selected,
            destructive,
            item.disabled,
        )
        .on_press_maybe(if item.disabled {
            None
        } else if submenu {
            Some(Trigger::Toggle)
        } else {
            item.action.map(Trigger::Forward)
        });
        let trigger = if expressive {
            trigger
                .minimum_height(48.)
                .collection_item(selected, ShapeScale::Medium, first, last)
        } else {
            trigger
        };
        first = false;
        let mut menu = build(
            trigger.into(),
            item.children.unwrap_or_default(),
            false,
            typography.clone(),
        );
        menu.style = style;
        menu.item = true;
        menu.submenu = submenu;
        menu.disabled = item.disabled;
        menu.placement = Placement::RightStart;
        let row = crate::staged::part(
            identity.guard(menu),
            crate::staged::Part::MenuRow(index, count),
        );
        index += 1;
        Some(row)
    }))
    .spacing(if expressive { 2 } else { 0 });
    panel(rows, expressive)
}

fn row_button<'a, Message: 'a>(
    content: Element<'a, Message>,
    style: MenuStyle,
    selected: bool,
    destructive: bool,
    disabled: bool,
) -> Button<'a, Message> {
    let expressive = style.recipe == crate::Recipe::Expressive;
    let vibrant = expressive && style.vibrant;
    Button::new(content)
        .variant(ButtonVariant::Text)
        .radius(0.0)
        .padding(if expressive { [8, 16] } else { [12, 12] })
        .width(Length::Fill)
        .palette(move |theme| {
            let c = theme.colors;
            if disabled {
                let foreground = if vibrant {
                    c.on_tertiary_container
                } else {
                    c.on_surface
                };
                (Color::TRANSPARENT, crate::theme::alpha(foreground, 0.38))
            } else if selected && vibrant {
                (c.tertiary, c.on_tertiary)
            } else if selected && expressive {
                (c.tertiary_container, c.on_tertiary_container)
            } else if selected {
                (c.secondary_container, c.on_secondary_container)
            } else {
                (
                    Color::TRANSPARENT,
                    if destructive {
                        c.error
                    } else if vibrant {
                        c.on_tertiary_container
                    } else {
                        c.on_surface
                    },
                )
            }
        })
}

fn panel<'a, Message: 'a>(
    rows: impl Into<Element<'a, Message>>,
    expressive: bool,
) -> Element<'a, Message> {
    widget::container(
        widget::scrollable(rows).width(Length::Fill).direction(
            widget::scrollable::Direction::Vertical(
                widget::scrollable::Scrollbar::new()
                    .width(3)
                    .scroller_width(3)
                    .spacing(3),
            ),
        ),
    )
    .padding(if expressive { [4, 4] } else { [8, 0] })
    .width(Length::Fill)
    .style(|theme: &Theme| widget::container::Style {
        text_color: Some(theme.colors.on_surface),
        ..Default::default()
    })
    .into()
}
/// A single button owns the popup trigger. Mirror the retained popup state
/// into the current view for split-button animation and toolbar focus.
pub(crate) fn action_menu<'a, Message: Clone + 'a>(
    trigger: Button<'a, ()>,
    items: impl IntoIterator<Item = MenuItem<'a, Message>>,
    typography: crate::Typography,
    expanded: Rc<Cell<bool>>,
    visible_height: Option<f32>,
) -> Menu<'a, Message> {
    let trigger = Element::from(trigger).map(|()| Trigger::Toggle);
    let mut menu = build(trigger, items, false, typography).placement(Placement::BottomEnd);
    menu.anchor = Anchor::Action {
        expanded,
        visible_height,
    };
    menu
}

pub(crate) fn split_menu<'a, Message: Clone + 'a>(
    items: impl IntoIterator<Item = MenuItem<'a, Message>>,
    typography: crate::Typography,
) -> Menu<'a, Message> {
    let trigger = Button::new(Element::new(crate::glyph::Glyph::Down))
        .padding([8, 12])
        .corner_roles([
            crate::ShapeScale::ExtraSmall,
            crate::ShapeScale::LargeIncreased,
            crate::ShapeScale::LargeIncreased,
            crate::ShapeScale::ExtraSmall,
        ])
        .expressive(true)
        .on_press(Trigger::Toggle)
        .into();
    build(trigger, items, false, typography)
}
/// An explicitly opened rich hint. Its actions dismiss it; Escape and outside
/// clicks dismiss it without a message. Passive trigger content is wrapped in a button.
pub(crate) fn rich_popup<'a, Message: Clone + 'a>(
    trigger: impl Into<Element<'a, Message>>,
    content: impl Into<Element<'a, Message>>,
) -> Menu<'a, Message> {
    let trigger: Element<'a, Message> = trigger.into();
    let trigger = Button::new(trigger.map(Trigger::Forward))
        .variant(ButtonVariant::Text)
        .on_press(Trigger::Toggle);
    Menu {
        content: Some(content.into()),
        width: 312.0,
        max_height: 480.0,
        surface: (crate::ShapeScale::Medium, 2),
        plain_surface: false,
        linear_focus: true,
        ..base(trigger.into(), false)
    }
}
impl<'a, Message> Menu<'a, Message> {
    fn content_tree(&self) -> Tree {
        self.content.as_ref().map_or_else(Tree::empty, Tree::new)
    }

    /// Choose the Expressive vertical menu or the original layout.
    pub fn recipe(mut self, recipe: crate::Recipe) -> Self {
        self.style.recipe = recipe;
        self
    }
    /// Use tertiary colors in the Expressive vertical menu, including submenus.
    pub fn vibrant(mut self, vibrant: bool) -> Self {
        self.style.vibrant = vibrant;
        self
    }
    /// Keep the menu open after activating a choice. Apply the message to
    /// your selection and rebuild with each item's updated selected flag.
    pub fn multi_select(mut self, enabled: bool) -> Self {
        self.style.multi_select = enabled;
        self
    }
    pub(crate) fn surface(mut self, radius: crate::ShapeScale, elevation: u8, high: bool) -> Self {
        self.surface = (radius, elevation);
        self.surface_high = high;
        self
    }
    pub(crate) fn close_when(mut self, predicate: impl Fn(&Message) -> bool + 'a) -> Self {
        self.close_when = Some(Box::new(predicate));
        self
    }
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(112.0);
        self
    }
    pub fn max_height(mut self, height: f32) -> Self {
        self.max_height = height.max(64.0);
        self
    }
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}
impl<Message: Clone> Widget<Message, Theme, Renderer> for Menu<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }
    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.trigger), self.content_tree()]
    }
    fn diff(&self, tree: &mut Tree) {
        tree.children[0].diff(&self.trigger);
        if let Some(content) = &self.content {
            tree.children[1].diff(content);
        }
        if self.disabled {
            *tree.state.downcast_mut::<State>() = State::default();
            if !self.context {
                tree.children[0] = Tree::new(&self.trigger);
            }
        }
        let popup = &tree.state.downcast_ref::<State>().popup;
        if self.content.is_none() && !popup.presence.visible(popup.open) {
            tree.children[1] = Tree::empty();
        }
    }
    fn size(&self) -> Size<Length> {
        self.trigger.as_widget().size()
    }
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.trigger
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }
    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if let Anchor::Action { expanded, .. } = &self.anchor {
            expanded.set(tree.state.downcast_ref::<State>().popup.open);
        }
        operation.custom(None, layout.bounds(), tree.state.downcast_mut::<State>());
        if self.disabled || tree.state.downcast_ref::<State>().popup.open {
            crate::focus::without_focus(
                &mut self.trigger,
                &mut tree.children[0],
                layout,
                renderer,
                operation,
            );
        } else {
            self.trigger.as_widget_mut().operate(
                &mut tree.children[0],
                layout,
                renderer,
                operation,
            );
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
        state.popup.synchronize();
        if let Anchor::Action { expanded, .. } = &self.anchor {
            expanded.set(state.popup.open);
        }
        let motion = state.popup.presence.motion.get();
        state.popup.presence.update_surface(
            state.popup.open,
            event,
            motion.menu_enter,
            motion.menu_exit,
            false,
            shell,
        );
        if self.item {
            let over = cursor.is_over(layout.bounds()) && cursor.is_over(*viewport);
            let now = match event {
                Event::Window(window::Event::RedrawRequested(now)) => *now,
                _ => crate::motion::now(),
            };
            if over
                && let Some(deadline) = state
                    .popup
                    .parent_pointer
                    .as_ref()
                    .and_then(|pointer| pointer.lock().unwrap().deadline(now))
                && !matches!(
                    event,
                    Event::Mouse(mouse::Event::ButtonPressed(_) | mouse::Event::ButtonReleased(_))
                        | Event::Keyboard(_)
                )
            {
                state.hover_since = None;
                shell.request_redraw_at(deadline);
                return;
            }
            if matches!(
                event,
                Event::Mouse(mouse::Event::CursorMoved { .. })
                    | Event::Window(window::Event::RedrawRequested(_))
            ) {
                if over && !self.disabled {
                    if self.submenu && !state.popup.open {
                        state.hover_since.get_or_insert(now);
                    } else if !self.submenu
                        && let Some(parent) = &state.parent
                        && parent.swap(0, Ordering::Relaxed) != 0
                    {
                        shell.invalidate_layout();
                        shell.request_redraw();
                    }
                } else {
                    state.hover_since = None;
                }
            }
            if self.submenu
                && over
                && !self.disabled
                && let Some(since) = state.hover_since
            {
                let now = match event {
                    Event::Window(window::Event::RedrawRequested(now)) => *now,
                    _ => crate::motion::now(),
                };
                if now >= since + Duration::from_millis(200) {
                    if !state.popup.open {
                        state.popup.show(match event {
                            Event::Window(window::Event::RedrawRequested(now)) => *now,
                            _ => crate::motion::now(),
                        });
                        tree.children[1] = self.content_tree();
                        shell.invalidate_layout();
                        shell.request_redraw();
                    }
                    if let Some(parent) = &state.parent {
                        parent.store(state.id, Ordering::Relaxed);
                    }
                    state.hover_since = None;
                } else {
                    shell.request_redraw_at(window::RedrawRequest::At(
                        since + Duration::from_millis(200),
                    ));
                }
            }
            if state
                .parent
                .as_ref()
                .is_some_and(|p| p.load(Ordering::Relaxed) != state.id)
            {
                state.popup.open = false;
            }
        }
        if matches!(event, Event::Window(window::Event::Unfocused)) {
            state.popup.close(shell);
            state.right_pressed = false;
        }
        if state.popup.open || (self.disabled && !self.context) {
            // Input belongs to the popup, but the invoker must still finish its
            // press/release animation while that popup remains open.
            if state.popup.open && matches!(event, Event::Window(_)) {
                let mut ignored = Vec::new();
                let mut local = Shell::new(&mut ignored);
                self.trigger.as_widget_mut().update(
                    &mut tree.children[0],
                    event,
                    layout,
                    mouse::Cursor::Unavailable,
                    renderer,
                    clipboard,
                    &mut local,
                    viewport,
                );
                forward_shell(shell, &local);
            }
            return;
        }
        if self.context && !self.disabled {
            let over = cursor.is_over(layout.bounds()) && cursor.is_over(*viewport);
            match event {
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)) if over => {
                    state.right_pressed = true;
                    shell.capture_event();
                    return;
                }
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Right))
                    if state.right_pressed =>
                {
                    state.right_pressed = false;
                    if over {
                        state.popup.show(match event {
                            Event::Window(window::Event::RedrawRequested(now)) => *now,
                            _ => crate::motion::now(),
                        });
                        state.context_anchor = cursor
                            .position()
                            .map(|point| Rectangle::new(point, Size::ZERO));
                        tree.children[1] = self.content_tree();
                        shell.invalidate_layout();
                        shell.request_redraw();
                    }
                    shell.capture_event();
                    return;
                }
                Event::Mouse(mouse::Event::CursorLeft) => state.right_pressed = false,
                _ => {}
            }
        }
        let keyboard_open = if let Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(key),
            modifiers,
            ..
        }) = event
        {
            let desired = if self.submenu {
                *key == keyboard::key::Named::ArrowRight
            } else if self.context {
                *key == keyboard::key::Named::ContextMenu
                    || (*key == keyboard::key::Named::F10 && modifiers.shift())
            } else if self.item {
                false
            } else {
                matches!(
                    key,
                    keyboard::key::Named::ArrowDown | keyboard::key::Named::ArrowUp
                )
            };
            desired
                && !self.disabled
                && crate::focus::has_focus(
                    &mut self.trigger,
                    &mut tree.children[0],
                    layout,
                    renderer,
                )
        } else {
            false
        };
        if keyboard_open {
            state.popup.show(match event {
                Event::Window(window::Event::RedrawRequested(now)) => *now,
                _ => crate::motion::now(),
            });
            state.popup.initial_focus = Some(
                if matches!(
                    event,
                    Event::Keyboard(keyboard::Event::KeyPressed {
                        key: keyboard::Key::Named(keyboard::key::Named::ArrowUp),
                        ..
                    })
                ) {
                    usize::MAX
                } else {
                    self.active
                },
            );
            tree.children[1] = self.content_tree();
            if let Some(parent) = &state.parent {
                parent.store(state.id, Ordering::Relaxed);
            }
            shell.capture_event();
            shell.invalidate_layout();
            shell.request_redraw();
            return;
        }
        let mut messages = Vec::new();
        let mut local = Shell::new(&mut messages);
        self.trigger.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            &mut local,
            viewport,
        );
        forward_shell(shell, &local);
        for message in messages {
            match message {
                Trigger::Forward(message) => shell.publish(message),
                Trigger::Toggle if !self.disabled => {
                    state.popup.show(match event {
                        Event::Window(window::Event::RedrawRequested(now)) => *now,
                        _ => crate::motion::now(),
                    });
                    state.popup.initial_focus =
                        matches!(event, Event::Keyboard(_)).then_some(self.active);
                    if let Some(parent) = &state.parent {
                        parent.store(state.id, Ordering::Relaxed);
                    }
                    state.context_anchor = None;
                    tree.children[1] = self.content_tree();
                    shell.invalidate_layout();
                    shell.request_redraw();
                }
                Trigger::Toggle => {}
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
        tree.state
            .downcast_ref::<State>()
            .popup
            .presence
            .motion
            .set(theme.effective_motion());
        if self.item && tree.state.downcast_ref::<State>().popup.open {
            use iced::advanced::Renderer as _;
            renderer.fill_quad(
                renderer::Quad {
                    bounds: layout.bounds(),
                    border: iced::Border {
                        radius: if self.style.recipe == crate::Recipe::Expressive {
                            theme.shapes.corners(crate::ShapeScale::Medium)
                        } else {
                            0.0.into()
                        },
                        ..Default::default()
                    },
                    ..Default::default()
                },
                crate::theme::alpha(theme.colors.on_surface, tokens::state::HOVER),
            );
        }
        let mut disabled_theme = theme.clone();
        if self.disabled && !self.context && !self.item && matches!(self.anchor, Anchor::Target) {
            disabled_theme.colors.primary = crate::theme::alpha(theme.colors.on_surface, 0.38);
            disabled_theme.colors.on_surface = disabled_theme.colors.primary;
            disabled_theme.colors.outline = crate::theme::alpha(theme.colors.on_surface, 0.12);
        }
        self.trigger.as_widget().draw(
            &tree.children[0],
            renderer,
            &disabled_theme,
            style,
            layout,
            if (self.disabled && !self.context) || tree.state.downcast_ref::<State>().popup.open {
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
        if self.disabled && !self.context {
            mouse::Interaction::None
        } else {
            self.trigger.as_widget().mouse_interaction(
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
        state.popup.synchronize();
        if self.item
            && state
                .parent
                .as_ref()
                .is_some_and(|p| p.load(Ordering::Relaxed) != state.id)
        {
            state.popup.open = false;
        }
        crate::focus::suppress_ring(
            &mut self.trigger,
            &mut tree.children[0],
            layout,
            renderer,
            state.popup.open,
        );
        if !state.popup.presence.visible(state.popup.open) {
            // The same view may be reopened without a message or rebuild.
            // Release both widget state and labels only once the exit ends.
            if matches!(self.source, Some(RowSource::Select(_))) {
                self.content = None;
                self.labels = Vec::new();
                tree.children[1] = Tree::empty();
            }
            return self
                .trigger
                .as_widget_mut()
                .overlay(
                    &mut tree.children[0],
                    layout,
                    renderer,
                    viewport,
                    translation,
                )
                .map(|overlay| {
                    overlay.map(&|message| match message {
                        Trigger::Forward(message) => message,
                        Trigger::Toggle => unreachable!("passive button has no overlay"),
                    })
                });
        }
        if (layout.bounds() + translation)
            .intersection(viewport)
            .is_none()
        {
            state.popup.open = false;
            return None;
        }
        // Wait for a visible overlay before creating rows. On an application
        // rebuild, reconcile with the retained open (or exiting) tree once,
        // preserving focus, scroll offsets and staged animation progress.
        if self.content.is_none() {
            let content = match self.source.take()? {
                RowSource::Items(make) => make(self.style, &mut self.groups),
                RowSource::Select(make) => {
                    let (content, labels) = make();
                    self.labels = labels;
                    self.source = Some(RowSource::Select(make));
                    content
                }
            };
            tree.children[1].diff(&content);
            self.content = Some(content);
        }
        let trigger_bounds = self.anchor.bounds(layout.bounds());
        let anchor = state.context_anchor.unwrap_or(trigger_bounds) + translation;
        use crate::anchored::Paper;
        let expressive = self.plain_surface && self.style.recipe == crate::Recipe::Expressive;
        Some(overlay::Element::new(Box::new(Anchored {
            content: self.content.as_mut()?,
            tree: &mut tree.children[1],
            anchor,
            placement: self.placement,
            width: if matches!(self.anchor, Anchor::Field { .. }) {
                self.width.max(anchor.width)
            } else {
                self.width
            },
            max_height: self.max_height,
            gap: if self.context || self.item { 0.0 } else { 4.0 },
            menu: Some(&mut state.popup),
            close_when: if self.style.multi_select {
                Some(&|_| false)
            } else {
                self.close_when.as_deref()
            },
            labels: &self.labels,
            reveal: None,
            surface: Some(if expressive {
                (crate::ShapeScale::Large, 2)
            } else {
                self.surface
            }),
            plain_surface: self.plain_surface,
            leaf_rows: matches!(self.source, Some(RowSource::Select(_))),
            paper: if expressive {
                Paper::Expressive {
                    vibrant: self.style.vibrant,
                    groups: &self.groups,
                }
            } else if self.surface_high {
                Paper::High
            } else {
                Paper::Default
            },
            linear_focus: self.linear_focus,
        })))
    }
}
impl<'a, Message: Clone + 'a> From<Menu<'a, Message>> for Element<'a, Message> {
    fn from(menu: Menu<'a, Message>) -> Self {
        Self::new(menu)
    }
}

#[derive(Clone, Debug)]
pub struct SelectOption<Value> {
    pub value: Value,
    pub label: String,
    pub disabled: bool,
}
impl<Value> SelectOption<Value> {
    pub fn new(value: Value, label: impl Into<String>) -> Self {
        Self {
            value,
            label: label.into(),
            disabled: false,
        }
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}
/// See the [rendered examples](crate::guide::components::select).
pub struct Select<'a, Value, Message> {
    typography: crate::Typography,
    label: String,
    options: Vec<SelectOption<Value>>,
    option_key: Option<Rc<dyn Fn(&Value) -> String + 'a>>,
    selected: Option<Value>,
    handler: Option<Box<dyn Fn(Value) -> Message + 'a>>,
    disabled: bool,
    width: f32,
    variant: crate::TextFieldVariant,
    recipe: crate::Recipe,
    supporting: Option<String>,
    error: bool,
    leading: Option<Element<'a, Message>>,
    background: Option<Box<dyn Fn(&Theme) -> iced::Color + 'a>>,
}
#[cfg_attr(iced_m3_doc_media, doc = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/generated/select-primary.md")))]
pub fn select<'a, Value, Message>(
    label: impl Into<String>,
    options: impl IntoIterator<Item = SelectOption<Value>>,
    selected: Option<Value>,
) -> Select<'a, Value, Message> {
    Select {
        typography: crate::Typography::default(),
        label: label.into(),
        options: options.into_iter().collect(),
        option_key: None,
        selected,
        handler: None,
        disabled: false,
        width: 240.0,
        variant: crate::TextFieldVariant::Outlined,
        recipe: crate::Recipe::Baseline,
        supporting: None,
        error: false,
        leading: None,
        background: None,
    }
}
impl<'a, Value, Message> Select<'a, Value, Message> {
    pub(crate) fn with_typography(mut self, typography: crate::Typography) -> Self {
        self.typography = typography;
        self
    }
    /// Set an explicit trigger fill. Outlined selects are transparent by default,
    /// with a real gap in the outline around the floating label.
    pub fn background(mut self, color: iced::Color) -> Self {
        self.background = Some(Box::new(move |_| color));
        self
    }
    /// Resolve the trigger surface from the active theme, as for a text field.
    /// This does not change the popup menu's elevated surface.
    pub fn background_with(mut self, color: impl Fn(&Theme) -> iced::Color + 'a) -> Self {
        self.background = Some(Box::new(color));
        self
    }
    /// Use the same geometry and colors as a text field with this recipe.
    pub fn recipe(mut self, recipe: crate::Recipe) -> Self {
        self.recipe = recipe;
        self
    }
    pub fn variant(mut self, variant: crate::TextFieldVariant) -> Self {
        self.variant = variant;
        self
    }
    pub fn supporting_text(mut self, text: impl Into<String>) -> Self {
        self.supporting = Some(text.into());
        self
    }
    pub fn error(mut self, text: impl Into<String>) -> Self {
        self.supporting = Some(text.into());
        self.error = true;
        self
    }
    pub fn leading(mut self, icon: impl Into<Element<'a, Message>>) -> Self {
        self.leading = Some(icon.into());
        self
    }
    /// Identify options independently of their display labels. Use stable,
    /// distinct keys when two choices can have the same label or a value
    /// can change without changing its label. Keys are resolved on demand.
    pub fn option_key<K: ToString>(mut self, key: impl Fn(&Value) -> K + 'a) -> Self {
        self.option_key = Some(Rc::new(move |value| key(value).to_string()));
        self
    }
    /// Build a message only when an enabled option is selected, never during view construction.
    pub fn on_select(mut self, handler: impl Fn(Value) -> Message + 'a) -> Self {
        self.handler = Some(Box::new(handler));
        self
    }
    /// Disable interaction without discarding the handler (default: false).
    /// Builder order does not affect this override. Clearing it still requires
    /// a handler before the control can respond.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(112.0);
        self
    }
}
#[derive(Clone)]
enum Selection<Message> {
    Select(usize),
    Forward(Message),
}

fn select_rows<'a, Value: PartialEq + 'a, Message: Clone + 'a>(
    data: Rc<Vec<SelectOption<Value>>>,
    selected: Rc<Option<Value>>,
    typography: &crate::Typography,
    key: Option<Rc<dyn Fn(&Value) -> String + 'a>>,
) -> (Element<'a, Selection<Message>>, Vec<String>) {
    let mut labels = Vec::with_capacity(data.len());
    let mut enabled = Vec::with_capacity(data.len());
    for (i, option) in data.iter().enumerate() {
        if !option.disabled {
            enabled.push(i);
            labels.push(option.label.trim().to_lowercase());
        }
    }
    let duplicate: std::collections::HashSet<String> = if key.is_none() {
        identity::duplicates(data.iter().map(|o| o.label.as_str()))
            .into_iter()
            .map(str::to_owned)
            .collect()
    } else {
        Default::default()
    };
    let style = typography.style(TypeScale::BodyLarge);
    let rows = choices::rows(data.len(), enabled, typography, move |i| {
        let option = &data[i];
        let identity = match &key {
            Some(key) => Identity::Key(key(&option.value)),
            None => Identity::new(&option.label, None, duplicate.contains(&option.label)),
        };
        let label = style.text(option.label.clone()).width(Length::Fill);
        let button = row_button(
            label.into(),
            MenuStyle::default(),
            selected.as_ref().as_ref() == Some(&option.value),
            false,
            option.disabled,
        )
        .on_press_maybe((!option.disabled).then_some(Selection::<Message>::Select(i)));
        crate::staged::part(
            identity.guard(button),
            crate::staged::Part::MenuRow(i, data.len()),
        )
    });
    (panel(rows, false), labels)
}

impl<'a, Value: Clone + PartialEq + 'a, Message: Clone + 'a> From<Select<'a, Value, Message>>
    for Element<'a, Message>
{
    fn from(select: Select<'a, Value, Message>) -> Self {
        let selected = select.selected;
        let options = Rc::new(select.options);
        let current = selected
            .as_ref()
            .and_then(|value| options.iter().find(|o| o.value == *value))
            .map_or("", |option| option.label.as_str());
        let disabled = select.disabled
            || select.handler.is_none()
            || options.iter().all(|option| option.disabled);
        let mut trigger = crate::text_field(&select.label, current)
            .with_typography(select.typography.clone())
            .variant(select.variant)
            .recipe(select.recipe)
            .width(select.width)
            .trailing(Element::new(DropArrow))
            .on_activate((!disabled).then_some(Trigger::Toggle));
        if let Some(background) = select.background {
            trigger = trigger.background_with(background);
        }
        if let Some(leading) = select.leading {
            trigger = trigger.leading(leading.map(Selection::Forward).map(Trigger::Forward));
        }
        if let Some(text) = select.supporting {
            trigger = if select.error {
                trigger.error(text)
            } else {
                trigger.supporting_text(text)
            };
        }
        let anchor = Anchor::Field {
            inset: trigger.inset(),
            height: trigger.field_height(),
        };
        let mut menu: Menu<'a, Selection<Message>> = base(trigger.into(), false)
            .width(select.width)
            .disabled(disabled);
        menu.anchor = anchor;
        // The keyboard index and type-ahead labels omit disabled options.
        // Actions keep the original data index, including disabled entries.
        menu.active = selected
            .as_ref()
            .and_then(|value| {
                options
                    .iter()
                    .filter(|option| !option.disabled)
                    .position(|option| option.value == *value)
            })
            .unwrap_or(0);
        let data = options.clone();
        let selected = Rc::new(selected);
        menu.source = Some(RowSource::Select(Box::new(move || {
            select_rows(
                data.clone(),
                selected.clone(),
                &select.typography,
                select.option_key.clone(),
            )
        })));
        Element::from(menu).map(move |event| match event {
            Selection::Select(i) => {
                select.handler.as_ref().expect("enabled select handler")(options[i].value.clone())
            }
            Selection::Forward(message) => message,
        })
    }
}

// A vector arrow shares the trigger foreground and avoids font-baseline offsets.
struct DropArrow;
impl<Message> Widget<Message, Theme, Renderer> for DropArrow {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(24.0), Length::Fixed(24.0))
    }
    fn layout(&mut self, _: &mut Tree, _: &Renderer, limits: &layout::Limits) -> layout::Node {
        layout::atomic(limits, 24.0, 24.0)
    }
    fn draw(
        &self,
        _: &Tree,
        renderer: &mut Renderer,
        _: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        use iced::advanced::{
            Renderer as _,
            svg::{Handle, Renderer as _},
        };
        static HANDLE: std::sync::OnceLock<Handle> = std::sync::OnceLock::new();
        let handle = HANDLE.get_or_init(|| Handle::from_memory(br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24"><path d="M7 9.5 L12 14.5 L17 9.5 Z"/></svg>"#.as_slice()));
        let bounds = layout.bounds();
        if let Some(clip) = bounds.intersection(viewport) {
            renderer.with_layer(clip, |renderer| {
                renderer.draw_svg(
                    crate::icon::tinted(handle.clone(), style.text_color),
                    bounds,
                    clip,
                )
            });
        }
    }
}
