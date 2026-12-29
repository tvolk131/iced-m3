//! Transient native editor. Leave the application value alone until Enter.
use super::*;
use iced::widget::{TextInput, text_input};
type Native = text_input::State<<Renderer as text::Renderer>::Paragraph>;

pub(super) struct Editor {
    pub invalid: bool,
    value: String,
    tree: Tree,
    style: TypeStyle,
    padding: f32,
}

pub(super) enum Result {
    Continue,
    Commit(usize),
    Cancel,
    Blur,
}

impl Editor {
    pub fn new(labels: &[String], selected: usize, initial: Option<String>) -> Self {
        let select_all = initial.is_none();
        let mut editor = Self {
            invalid: false,
            value: initial.unwrap_or_else(|| labels[selected].clone()),
            tree: Tree::empty(),
            padding: 0.,
            style: TypeStyle::baseline(TypeScale::DisplayLarge),
        };
        editor.tree = Tree::new(&editor.input() as &dyn Widget<String, Theme, Renderer>);
        let native = editor.tree.state.downcast_mut::<Native>();
        native.focus();
        if select_all {
            native.select_all();
        } else {
            editor.complete(labels);
        }
        editor
    }
    fn input(&self) -> TextInput<'static, String, Theme> {
        let invalid = self.invalid;
        text_input("", &self.value)
            .font(self.style.font)
            .size(self.style.size)
            .line_height(text::LineHeight::Absolute(self.style.line_height.into()))
            .align_x(iced::alignment::Horizontal::Center)
            .padding([self.padding, 6.])
            .on_input(std::convert::identity)
            .style(move |theme: &Theme, _| {
                let c = theme.colors;
                let ink = if invalid { c.error } else { c.primary };
                text_input::Style {
                    background: c.surface_container_lowest.into(),
                    border: Border {
                        radius: theme
                            .shapes
                            .radius(crate::ShapeScale::Large)
                            .max(16.)
                            .into(),
                        color: ink,
                        width: 2.,
                    },
                    value: ink,
                    selection: c.secondary_container,
                    placeholder: c.on_surface_variant,
                    icon: ink,
                }
            })
    }
    pub fn layout(&mut self, r: &Renderer, area: Rectangle, style: TypeStyle) -> layout::Node {
        self.style = style;
        self.padding = ((area.height - style.line_height) / 2.).max(0.);
        self.input()
            .layout(
                &mut self.tree,
                r,
                &layout::Limits::new(area.size(), area.size()),
                None,
            )
            .move_to(area.position())
    }
    pub fn operate(&mut self, l: Layout<'_>, r: &Renderer, op: &mut dyn Operation) {
        self.input().operate(&mut self.tree, l, r, op);
    }
    pub fn draw(
        &self,
        r: &mut Renderer,
        theme: &Theme,
        l: Layout<'_>,
        cursor: mouse::Cursor,
        v: &Rectangle,
    ) {
        self.input().draw(&self.tree, r, theme, l, cursor, None, v);
    }
    fn complete(&mut self, labels: &[String]) {
        if self.value.is_empty() || self.value.bytes().all(|b| b.is_ascii_digit()) {
            return;
        }
        let prefix = self.value.to_lowercase();
        if labels.iter().any(|l| l.to_lowercase() == prefix) {
            return;
        }
        if let Some(label) = labels
            .iter()
            .find(|l| l.to_lowercase().starts_with(&prefix))
        {
            let start = self.value.graphemes(true).count();
            self.value = label.clone();
            self.tree
                .state
                .downcast_mut::<Native>()
                .select_range(start, usize::MAX);
        }
    }
    pub fn focused(&self) -> bool {
        self.tree.state.downcast_ref::<Native>().is_focused()
    }
    fn matched(&self, labels: &[String]) -> Option<usize> {
        let value = self.value.trim().to_lowercase();
        let exact = labels.iter().position(|l| l.to_lowercase() == value);
        if exact.is_some() || value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
            return exact;
        }
        // The minute field displays 07 but also accepts 7. Never silently
        // parse a sign, overflow or a partially numeric label as a number.
        labels.iter().position(|l| {
            value.len() <= l.len()
                && l.bytes().all(|b| b.is_ascii_digit())
                && l.trim_start_matches('0') == value.trim_start_matches('0')
        })
    }
    pub fn update<Message>(
        &mut self,
        event: &Event,
        l: Layout<'_>,
        cursor: mouse::Cursor,
        r: &Renderer,
        cb: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        v: &Rectangle,
        labels: &[String],
    ) -> Result {
        if matches!(event, Event::Window(window::Event::Unfocused)) {
            return Result::Blur;
        }
        if let Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(key),
            ..
        }) = event
            && self.focused()
        {
            match key {
                Named::Escape => {
                    shell.capture_event();
                    return Result::Cancel;
                }
                Named::Enter => {
                    shell.capture_event();
                    if let Some(index) = self.matched(labels) {
                        return Result::Commit(index);
                    }
                    self.invalid = true;
                    shell.invalidate_layout();
                    shell.request_redraw();
                    return Result::Continue;
                }
                _ => {}
            }
        }
        let mut changes = Vec::new();
        let mut local = Shell::new(&mut changes);
        let cursor = if cursor.is_over(*v) {
            cursor
        } else {
            mouse::Cursor::Unavailable
        };
        self.input()
            .update(&mut self.tree, event, l, cursor, r, cb, &mut local, v);
        crate::anchored::forward_shell(shell, &local);
        if !self.focused() {
            return Result::Blur;
        }
        if let Some(value) = changes.pop() {
            self.value = value;
            self.invalid = false;
            if matches!(
                event,
                Event::Keyboard(keyboard::Event::KeyPressed { text: Some(_), .. })
            ) {
                self.complete(labels);
            }
            shell.invalidate_layout();
            shell.request_redraw();
        }
        Result::Continue
    }
}
