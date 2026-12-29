//! Keyboard traversal for Material and native iced focusable widgets.
use crate::{Element, Theme};
mod operations;
use iced::advanced::{
    Clipboard, Layout, Shell, Widget, layout,
    widget::{
        Operation, Tree,
        operation::focusable::{self, Focusable},
        tree,
    },
};
use iced::{Event, Rectangle, Renderer, keyboard, mouse, widget};
use operations::{Entries, Reveal, Roving, ScrollChanges, Select, Traversal};

#[derive(Debug)]
pub(crate) struct Focus {
    pub focused: bool,
    pub visible: bool,
    pub suppressed: bool,
    pub key: Option<keyboard::key::Named>,
    pub id: widget::Id,
}
impl Default for Focus {
    fn default() -> Self {
        Self {
            focused: false,
            visible: false,
            suppressed: false,
            key: None,
            id: widget::Id::unique(),
        }
    }
}
impl Focusable for Focus {
    fn is_focused(&self) -> bool {
        self.focused
    }
    fn focus(&mut self) {
        self.focused = true;
        self.visible = true;
    }
    fn unfocus(&mut self) {
        self.focused = false;
        self.visible = false;
        self.key = None;
    }
}
fn apply<Message>(
    content: &mut Element<'_, Message>,
    tree: &mut Tree,
    layout: Layout<'_>,
    renderer: &Renderer,
    mut op: Box<dyn Operation>,
) {
    loop {
        content
            .as_widget_mut()
            .operate(tree, layout, renderer, op.as_mut());
        match op.finish() {
            iced::advanced::widget::operation::Outcome::Chain(next) => op = next,
            _ => break,
        }
    }
}
/// Handle Tab inside an overlay or a focus scope. Traversal wraps within it.
pub(crate) fn tab<Message>(
    content: &mut Element<'_, Message>,
    tree: &mut Tree,
    layout: Layout<'_>,
    renderer: &Renderer,
    event: &Event,
    shell: &mut Shell<'_, Message>,
) -> bool {
    if let Event::Keyboard(keyboard::Event::KeyPressed {
        key: keyboard::Key::Named(keyboard::key::Named::Tab),
        modifiers,
        ..
    }) = event
    {
        cycle(content, tree, layout, renderer, modifiers.shift());
        shell.capture_event();
        shell.request_redraw();
        true
    } else {
        false
    }
}
pub(crate) fn cycle<Message>(
    content: &mut Element<'_, Message>,
    tree: &mut Tree,
    layout: Layout<'_>,
    renderer: &Renderer,
    reverse: bool,
) {
    let mut query = Entries {
        traversal: Traversal::Tab { reverse },
        ..Default::default()
    };
    content
        .as_widget_mut()
        .operate(tree, layout, renderer, &mut query);
    let total = query.items.len();
    if total > 0 {
        let focused = query.items.iter().position(|(_, _, focused)| *focused);
        let next = match (focused, reverse) {
            (Some(i), false) => (i + 1) % total,
            (Some(i), true) => (i + total - 1) % total,
            (None, false) => 0,
            (None, true) => total - 1,
        };
        select_with(content, tree, layout, renderer, next, query.traversal);
    }
}

/// Move within a nonmodal popup without wrapping. False hands focus back to its invoker.
pub(crate) fn advance<Message>(
    content: &mut Element<'_, Message>,
    tree: &mut Tree,
    layout: Layout<'_>,
    renderer: &Renderer,
    reverse: bool,
) -> bool {
    let mut query = Entries {
        traversal: Traversal::Tab { reverse },
        ..Default::default()
    };
    content
        .as_widget_mut()
        .operate(tree, layout, renderer, &mut query);
    let total = query.items.len();
    let current = query.items.iter().position(|(_, _, focused)| *focused);
    let next = match (current, reverse) {
        (Some(i), true) => i.checked_sub(1),
        (Some(i), false) => (i + 1 < total).then_some(i + 1),
        (None, true) => total.checked_sub(1),
        (None, false) => (total > 0).then_some(0),
    };
    if let Some(next) = next {
        select_with(content, tree, layout, renderer, next, query.traversal);
        true
    } else {
        false
    }
}

pub(crate) fn clear<Message>(
    content: &mut Element<'_, Message>,
    tree: &mut Tree,
    layout: Layout<'_>,
    renderer: &Renderer,
) {
    apply(
        content,
        tree,
        layout,
        renderer,
        Box::new(focusable::unfocus::<()>()),
    );
}
/// Reveal the focused descendant in every enclosing scrollable, including
/// nested horizontal/vertical scrolling. Only scroll as far as needed.
pub(crate) fn reveal<Message>(
    content: &mut Element<'_, Message>,
    tree: &mut Tree,
    layout: Layout<'_>,
    renderer: &Renderer,
) {
    reveal_at(content, tree, layout, renderer, None);
}
fn reveal_at<Message>(
    content: &mut Element<'_, Message>,
    tree: &mut Tree,
    layout: Layout<'_>,
    renderer: &Renderer,
    index: Option<usize>,
) {
    let mut query = Reveal::at(index);
    content
        .as_widget_mut()
        .operate(tree, layout, renderer, &mut query);
    if !query.changes.is_empty() {
        content.as_widget_mut().operate(
            tree,
            layout,
            renderer,
            &mut ScrollChanges {
                changes: query.changes,
                index: 0,
            },
        );
    }
}
pub(crate) fn has_focus<Message>(
    content: &mut Element<'_, Message>,
    tree: &mut Tree,
    layout: Layout<'_>,
    renderer: &Renderer,
) -> bool {
    let mut query = Entries::default();
    content
        .as_widget_mut()
        .operate(tree, layout, renderer, &mut query);
    query.items.iter().any(|(_, _, focused)| *focused)
}
pub(crate) fn focused_index<Message>(
    content: &mut Element<'_, Message>,
    tree: &mut Tree,
    layout: Layout<'_>,
    renderer: &Renderer,
) -> Option<usize> {
    let mut query = Entries::default();
    content
        .as_widget_mut()
        .operate(tree, layout, renderer, &mut query);
    query.items.iter().position(|(_, _, focused)| *focused)
}

#[derive(Clone)]
pub(crate) struct Bookmark {
    id: Option<widget::Id>,
    index: usize,
    cursor: Option<widget::text_input::cursor::State>,
}
type NativeInput =
    widget::text_input::State<<Renderer as iced::advanced::text::Renderer>::Paragraph>;
fn native_cursor(
    tree: &mut Tree,
    restore: Option<widget::text_input::cursor::State>,
) -> Option<widget::text_input::cursor::State> {
    if tree.tag == tree::Tag::of::<NativeInput>() {
        let state = tree.state.downcast_mut::<NativeInput>();
        if state.is_focused() {
            let cursor = state.cursor().state(&widget::text_input::Value::new(
                iced::advanced::widget::operation::TextInput::text(state),
            ));
            if let Some(restore) = restore {
                match restore {
                    widget::text_input::cursor::State::Index(index) => state.move_cursor_to(index),
                    widget::text_input::cursor::State::Selection { start, end } => {
                        state.select_range(start, end)
                    }
                }
            }
            return Some(cursor);
        }
    }
    tree.children
        .iter_mut()
        .find_map(|child| native_cursor(child, restore))
}
pub(crate) fn remember<Message>(
    content: &mut Element<'_, Message>,
    tree: &mut Tree,
    layout: Layout<'_>,
    renderer: &Renderer,
) -> Option<Bookmark> {
    let mut query = Entries {
        traversal: Traversal::Roving,
        ..Default::default()
    };
    content
        .as_widget_mut()
        .operate(tree, layout, renderer, &mut query);
    query
        .items
        .iter()
        .enumerate()
        .find(|(_, (_, _, focused))| *focused)
        .map(|(index, (id, _, _))| Bookmark {
            id: id.clone(),
            index,
            cursor: native_cursor(tree, None),
        })
}
pub(crate) fn restore<Message>(
    bookmark: &Bookmark,
    content: &mut Element<'_, Message>,
    tree: &mut Tree,
    layout: Layout<'_>,
    renderer: &Renderer,
) {
    let mut query = Entries {
        traversal: Traversal::Roving,
        ..Default::default()
    };
    content
        .as_widget_mut()
        .operate(tree, layout, renderer, &mut query);
    let index = bookmark
        .id
        .as_ref()
        .and_then(|id| {
            query
                .items
                .iter()
                .position(|(other, _, _)| other.as_ref() == Some(id))
        })
        .unwrap_or(bookmark.index.min(query.items.len().saturating_sub(1)));
    select(content, tree, layout, renderer, index);
    if let Some(cursor) = bookmark.cursor {
        // Native iced focus() moves the caret to the end. Restore its public
        // cursor/selection state after focus, without replacing the native editor.
        native_cursor(tree, Some(cursor));
    }
}
pub(crate) fn select<Message>(
    content: &mut Element<'_, Message>,
    tree: &mut Tree,
    layout: Layout<'_>,
    renderer: &Renderer,
    index: usize,
) {
    select_with(content, tree, layout, renderer, index, Traversal::Roving);
}
pub(crate) fn select_all<Message>(
    content: &mut Element<'_, Message>,
    tree: &mut Tree,
    layout: Layout<'_>,
    renderer: &Renderer,
    index: usize,
) {
    select_with(content, tree, layout, renderer, index, Traversal::All);
}
fn select_with<Message>(
    content: &mut Element<'_, Message>,
    tree: &mut Tree,
    layout: Layout<'_>,
    renderer: &Renderer,
    index: usize,
    traversal: Traversal,
) {
    content.as_widget_mut().operate(
        tree,
        layout,
        renderer,
        &mut Select {
            index,
            current: 0,
            traversal,
        },
    );
    reveal(content, tree, layout, renderer);
}
/// Wrap the app root to enable Tab/Shift+Tab traversal. Modal components provide
/// their own scope, keeping focus out of covered content.
/// Primary clicks move/clear focus; secondary clicks preserve editing focus.
pub fn scope<'a, Message: 'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    Element::new(Scope {
        content: content.into(),
        navigation: Navigation::Tab,
    })
}
/// A single Tab stop whose enabled controls can be traversed with arrow keys.
/// Children get first refusal so editors and sliders keep their editing keys.
/// Unhandled arrows and Home/End navigate the group. Enter/Space activate.
/// Focus returns to the most recently focused item; Tab leaves the group.
pub fn group<'a, Message: 'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    group_with_active(content, 0)
}
/// Like [`group`], with an initial active index among the enabled controls.
/// Changing this index changes the group's next entry point without stealing focus.
pub fn group_with_active<'a, Message: 'a>(
    content: impl Into<Element<'a, Message>>,
    active: usize,
) -> Element<'a, Message> {
    Element::new(Scope {
        content: content.into(),
        navigation: Navigation::Group(active),
    })
}
pub(crate) fn grid<'a, Message: 'a>(
    content: impl Into<Element<'a, Message>>,
    active: usize,
) -> Element<'a, Message> {
    Element::new(Scope {
        content: content.into(),
        navigation: Navigation::Grid(active),
    })
}
pub(crate) fn radio_group<'a, Message: 'a>(
    content: impl Into<Element<'a, Message>>,
    selected: Option<usize>,
    on_arrow: impl Fn(usize) -> Option<Message> + 'a,
) -> Element<'a, Message> {
    Element::new(Scope {
        content: content.into(),
        navigation: Navigation::Radio {
            selected,
            on_arrow: Box::new(on_arrow),
        },
    })
}
struct Scope<'a, Message> {
    content: Element<'a, Message>,
    navigation: Navigation<'a, Message>,
}
enum Navigation<'a, Message> {
    Tab,
    Group(usize),
    Grid(usize),
    Radio {
        selected: Option<usize>,
        on_arrow: Box<dyn Fn(usize) -> Option<Message> + 'a>,
    },
}
impl<Message> Navigation<'_, Message> {
    fn active(&self) -> usize {
        match self {
            Self::Tab => 0,
            Self::Group(active) | Self::Grid(active) => *active,
            Self::Radio { selected, .. } => selected.unwrap_or(0),
        }
    }
}
#[derive(Default)]
struct State {
    remembered: usize,
    preferred: usize,
    reveal_pending: bool,
}
impl<Message> Widget<Message, Theme, Renderer> for Scope<'_, Message> {
    crate::widget_delegate::delegate!(
        Message,
        content,
        [children, size, draw, mouse_interaction, overlay]
    );

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }
    fn state(&self) -> tree::State {
        let active = self.navigation.active();
        tree::State::new(State {
            remembered: active,
            preferred: active,
            reveal_pending: true,
        })
    }
    fn diff(&self, t: &mut Tree) {
        t.diff_children(std::slice::from_ref(&self.content));
        let state = t.state.downcast_mut::<State>();
        let active = self.navigation.active();
        if state.preferred != active {
            state.preferred = active;
            state.remembered = active;
            state.reveal_pending = true;
        }
    }
    fn layout(&mut self, t: &mut Tree, r: &Renderer, l: &layout::Limits) -> layout::Node {
        let node = self
            .content
            .as_widget_mut()
            .layout(&mut t.children[0], r, l);
        let state = t.state.downcast_mut::<State>();
        if !matches!(self.navigation, Navigation::Tab) && state.reveal_pending {
            state.reveal_pending = false;
            let layout = Layout::new(&node);
            if !has_focus(&mut self.content, &mut t.children[0], layout, r) {
                reveal_at(
                    &mut self.content,
                    &mut t.children[0],
                    layout,
                    r,
                    Some(self.navigation.active()),
                );
            }
        }
        node
    }
    fn operate(&mut self, t: &mut Tree, l: Layout<'_>, r: &Renderer, o: &mut dyn Operation) {
        if !matches!(self.navigation, Navigation::Tab) {
            let mut query = Entries::default();
            self.content
                .as_widget_mut()
                .operate(&mut t.children[0], l, r, &mut query);
            let state = t.state.downcast_mut::<State>();
            let focused = query.items.iter().position(|(_, _, focused)| *focused);
            if let Some(index) = focused {
                state.remembered = index;
            }
            let mut mode = Traversal::All;
            o.custom(None, l.bounds(), &mut mode);
            if mode != Traversal::All {
                // Keep exposing the focused control on exit so it is unfocused.
                // Only a fresh Tab entry uses the controlled radio selection.
                let last = query.items.len().saturating_sub(1);
                let active = match (&self.navigation, mode, focused) {
                    (Navigation::Radio { selected, .. }, Traversal::Tab { reverse }, None) => {
                        selected.unwrap_or(if reverse { last } else { 0 })
                    }
                    _ => state.remembered.min(last),
                };
                self.content.as_widget_mut().operate(
                    &mut t.children[0],
                    l,
                    r,
                    &mut Roving {
                        inner: o,
                        index: &mut 0,
                        active,
                    },
                );
                return;
            }
        }
        self.content
            .as_widget_mut()
            .operate(&mut t.children[0], l, r, o);
    }

    fn update(
        &mut self,
        t: &mut Tree,
        e: &Event,
        l: Layout<'_>,
        c: mouse::Cursor,
        r: &Renderer,
        cb: &mut dyn Clipboard,
        s: &mut Shell<'_, Message>,
        v: &Rectangle,
    ) {
        let arrows = !matches!(self.navigation, Navigation::Tab);
        if !arrows && tab(&mut self.content, &mut t.children[0], l, r, e, s) {
            return;
        }
        if arrows {
            self.content
                .as_widget_mut()
                .update(&mut t.children[0], e, l, c, r, cb, s, v);
            if s.is_event_captured() {
                return;
            }
        }
        if arrows
            && let Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(key),
                modifiers,
                ..
            }) = e
            && modifiers.is_empty()
            && matches!(
                key,
                keyboard::key::Named::ArrowLeft
                    | keyboard::key::Named::ArrowRight
                    | keyboard::key::Named::ArrowUp
                    | keyboard::key::Named::ArrowDown
                    | keyboard::key::Named::Home
                    | keyboard::key::Named::End
            )
        {
            use keyboard::key::Named;
            let mut query = Entries::default();
            self.content
                .as_widget_mut()
                .operate(&mut t.children[0], l, r, &mut query);
            if let Some(current) = query.items.iter().position(|(_, _, focused)| *focused) {
                let n = query.items.len();
                let grid = matches!(self.navigation, Navigation::Grid(_));
                let next = match key {
                    Named::Home | Named::End if grid => {
                        let y = query.items[current].1.center_y();
                        let mut row = query
                            .items
                            .iter()
                            .enumerate()
                            .filter(|(_, (_, b, _))| (b.center_y() - y).abs() < 1.0);
                        if *key == Named::Home {
                            row.next().map_or(current, |(i, _)| i)
                        } else {
                            row.next_back().map_or(current, |(i, _)| i)
                        }
                    }
                    Named::Home => 0,
                    Named::End => n - 1,
                    Named::ArrowUp | Named::ArrowDown if grid => {
                        let bounds = query.items[current].1;
                        let direction = if *key == Named::ArrowUp { -1.0 } else { 1.0 };
                        query
                            .items
                            .iter()
                            .enumerate()
                            .filter(|(_, (_, b, _))| {
                                (b.center_y() - bounds.center_y()) * direction > 1.0
                            })
                            .min_by(|(_, (_, a, _)), (_, (_, b, _))| {
                                let score = |b: &Rectangle| {
                                    (b.center_x() - bounds.center_x()).abs() * 1000.0
                                        + (b.center_y() - bounds.center_y()).abs()
                                };
                                score(a).total_cmp(&score(b))
                            })
                            .map_or(current, |(i, _)| i)
                    }
                    Named::ArrowLeft | Named::ArrowUp => (current + n - 1) % n,
                    _ => (current + 1) % n,
                };
                select(&mut self.content, &mut t.children[0], l, r, next);
                t.state.downcast_mut::<State>().remembered = next;
                if next != current
                    && !matches!(key, Named::Home | Named::End)
                    && let Navigation::Radio { on_arrow, .. } = &self.navigation
                    && let Some(message) = on_arrow(next)
                {
                    s.publish(message);
                }
                s.capture_event();
                s.request_redraw();
                return;
            }
        }
        if !arrows {
            if matches!(
                e,
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                    | Event::Touch(iced::touch::Event::FingerPressed { .. })
            ) {
                clear(&mut self.content, &mut t.children[0], l, r);
            }
            self.content
                .as_widget_mut()
                .update(&mut t.children[0], e, l, c, r, cb, s, v);
        }
        if !arrows && matches!(e, Event::Keyboard(keyboard::Event::KeyPressed { .. })) {
            reveal(&mut self.content, &mut t.children[0], l, r);
        }
    }
}

pub(crate) fn without_focus<Message>(
    content: &mut Element<'_, Message>,
    tree: &mut Tree,
    layout: Layout<'_>,
    renderer: &Renderer,
    operation: &mut dyn Operation,
) {
    content.as_widget_mut().operate(
        tree,
        layout,
        renderer,
        &mut Roving {
            inner: operation,
            index: &mut 0,
            active: usize::MAX,
        },
    );
}

/// Keep an invoker's focus for restoration while drawing focus only in its popup.
pub(crate) fn suppress_ring<Message>(
    content: &mut Element<'_, Message>,
    tree: &mut Tree,
    layout: Layout<'_>,
    renderer: &Renderer,
    suppressed: bool,
) {
    struct Ring(bool);
    impl Operation for Ring {
        fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
            visit(self);
        }
        fn custom(&mut self, _: Option<&widget::Id>, _: Rectangle, state: &mut dyn std::any::Any) {
            if let Some(focus) = state.downcast_mut::<Focus>() {
                focus.suppressed = self.0;
            }
        }
    }
    content
        .as_widget_mut()
        .operate(tree, layout, renderer, &mut Ring(suppressed));
}
