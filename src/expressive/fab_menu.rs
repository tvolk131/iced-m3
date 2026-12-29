//! A controlled, end-aligned FAB menu with a stationary close action.
use super::FabMenuItem;
use crate::{Button, Element, FabColor, FabSize, Theme, TypeScale, focus};
use iced::{
    Event, Rectangle, Renderer,
    advanced::{
        Clipboard, Layout, Shell, Widget, layout,
        widget::{Operation, Tree, tree},
    },
    keyboard::{self, key::Named},
    mouse, widget,
};

/// Expressive FAB menu. Keep it mounted at the bottom end of the window.
/// The application changes `open` on toggle and after accepting an item.
pub struct FabMenu<'a, Message> {
    icon: Element<'a, Message>,
    toggle: Message,
    items: Vec<FabMenuItem<'a, Message>>,
    open: bool,
    size: FabSize,
    color: FabColor,
    accent: bool,
    max_height: f32,
    typography: crate::Typography,
}
impl<'a, Message> FabMenu<'a, Message> {
    pub fn new(
        icon: impl Into<Element<'a, Message>>,
        open: bool,
        toggle: Message,
        items: impl IntoIterator<Item = FabMenuItem<'a, Message>>,
    ) -> Self {
        Self {
            icon: icon.into(),
            toggle,
            open,
            items: items.into_iter().collect(),
            color: FabColor::Primary,
            size: FabSize::Regular,
            accent: false,
            max_height: f32::INFINITY,
            typography: Default::default(),
        }
    }
    /// The closed button uses this size. The close button is always 56px.
    pub fn size(mut self, size: FabSize) -> Self {
        self.size = size;
        self
    }
    /// Choose the accent for the close button and matching container for
    /// actions. The legacy Surface launcher uses a primary menu.
    pub fn color(mut self, color: FabColor) -> Self {
        self.color = color;
        self
    }
    /// Use an accent fill for the closed button too.
    pub fn accent(mut self, accent: bool) -> Self {
        self.accent = accent;
        self
    }
    /// Cap the entire menu, including the pinned close button. This is useful
    /// in a parent that offers unlimited vertical space.
    pub fn max_height(mut self, height: f32) -> Self {
        if height.is_finite() {
            self.max_height = height.max(56.);
        }
        self
    }
    pub fn with_typography(mut self, typography: crate::Typography) -> Self {
        self.typography = typography;
        self
    }
}

impl<'a, Message: Clone + 'a> From<FabMenu<'a, Message>> for Element<'a, Message> {
    fn from(menu: FabMenu<'a, Message>) -> Self {
        let color = match menu.color {
            FabColor::Surface => FabColor::Primary,
            color => color,
        };
        let items = widget::Column::with_children(menu.items.into_iter().map(|item| {
            let label = menu.typography.text(item.label, TypeScale::TitleMedium);
            Button::new(
                widget::row![
                    label,
                    widget::container(item.icon).center_x(24).center_y(24),
                ]
                .spacing(8)
                .align_y(iced::Alignment::Center),
            )
            .padding([0, 24])
            .minimum_height(56.)
            .palette(move |theme| color.palette(theme, false, false))
            .elevation_levels(0, 4)
            .expressive(true)
            .on_press(item.action)
            .disabled(item.disabled)
            .into()
        }))
        .spacing(4)
        .align_x(iced::Alignment::End);
        let list = widget::scrollable(items).direction(widget::scrollable::Direction::Vertical(
            widget::scrollable::Scrollbar::new()
                .width(3)
                .scroller_width(3)
                .spacing(4),
        ));
        let actions = crate::reveal::reveal(
            widget::container(list).padding(iced::Padding::ZERO.bottom(8.)),
            menu.open,
            false,
        );
        let size = if menu.open {
            FabSize::Regular
        } else {
            menu.size
        };
        let icon = if menu.open {
            static CLOSE: std::sync::OnceLock<iced::advanced::svg::Handle> =
                std::sync::OnceLock::new();
            let handle = CLOSE.get_or_init(|| iced::advanced::svg::Handle::from_memory(
                br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20"><path d="M4 4L16 16M16 4L4 16" stroke="black" stroke-width="2" stroke-linecap="round"/></svg>"#.as_slice()));
            crate::icon(handle.clone()).size(20).into()
        } else {
            menu.icon
        };
        let fill = if menu.open { color } else { menu.color };
        let toggle = Button::new(icon)
            .width(size.dimension())
            .height(size.dimension())
            .padding(0)
            .target_size(crate::TargetSize::Touch)
            .corner_roles([size.shape(); 4])
            .pressed_roles([crate::ShapeScale::Large; 4])
            .selected(menu.open)
            .expressive(true)
            .elevation_levels(3, 4)
            .palette(move |theme| fill.palette(theme, menu.open || menu.accent, false))
            .on_press(menu.toggle.clone());
        // Measure the launcher first so a constrained list can never push
        // it out of view. Keyboard traversal follows this same order.
        Element::new(Pinned {
            content: widget::column![toggle, actions]
                .align_x(iced::Alignment::End)
                .into(),
            open: menu.open,
            toggle: menu.toggle,
            max_height: menu.max_height,
        })
    }
}

struct Pinned<'a, Message> {
    content: Element<'a, Message>,
    open: bool,
    toggle: Message,
    max_height: f32,
}

#[derive(Default)]
struct State {
    open: bool,
    focused: bool,
    restore: bool,
}

impl<Message: Clone> Widget<Message, Theme, Renderer> for Pinned<'_, Message> {
    crate::widget_delegate::delegate!(
        Message,
        content,
        [children, size, draw, mouse_interaction, overlay]
    );

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }
    fn state(&self) -> tree::State {
        tree::State::new(State {
            open: self.open,
            ..Default::default()
        })
    }
    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State>();
        if state.open != self.open {
            state.restore |= state.focused;
            state.open = self.open;
        }
        tree.diff_children(std::slice::from_ref(&self.content));
    }
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let column = self.content.as_widget_mut().layout(
            &mut tree.children[0],
            renderer,
            &limits.max_height(self.max_height),
        );
        let [toggle, actions] = column.children() else {
            unreachable!()
        };
        // Reverse the visual order while leaving the focus order intact.
        let node = layout::Node::with_children(
            column.size(),
            vec![
                toggle
                    .clone()
                    .move_to((toggle.bounds().x, actions.size().height)),
                actions.clone().move_to((actions.bounds().x, 0.)),
            ],
        );
        let state = tree.state.downcast_mut::<State>();
        if std::mem::take(&mut state.restore) {
            focus::select(
                &mut self.content,
                &mut tree.children[0],
                Layout::new(&node),
                renderer,
                0,
            );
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
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, op);
        tree.state.downcast_mut::<State>().focused =
            focus::has_focus(&mut self.content, &mut tree.children[0], layout, renderer);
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
        let child = &mut tree.children[0];
        if self.open
            && let Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(key @ (Named::ArrowDown | Named::ArrowUp | Named::Escape)),
                repeat,
                modifiers,
                ..
            }) = event
            && modifiers.is_empty()
            && focus::has_focus(&mut self.content, child, layout, renderer)
        {
            if *key == Named::Escape {
                if !repeat {
                    shell.publish(self.toggle.clone());
                }
            } else {
                focus::cycle(
                    &mut self.content,
                    child,
                    layout,
                    renderer,
                    *key == Named::ArrowUp,
                );
            }
            shell.capture_event();
            shell.request_redraw();
            return;
        }
        self.content.as_widget_mut().update(
            child, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
        if matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(_))
                | Event::Touch(iced::touch::Event::FingerPressed { .. })
        ) {
            tree.state.downcast_mut::<State>().focused =
                focus::has_focus(&mut self.content, child, layout, renderer);
        }
    }
}
