//! Anchored completions that leave editing, selection and IME with TextInput.
use super::*;
use crate::anchored::{Anchored, Placement, PopupState};
use iced::keyboard::key::Named;
use std::rc::Rc;

pub(super) struct Suggestions<'a, Message> {
    matches: Rc<[String]>,
    rows: Option<Element<'a, Message>>,
}

impl<Message> Suggestions<'_, Message> {
    pub(super) fn new(values: impl IntoIterator<Item = impl Into<String>>, value: &str) -> Self {
        let query = value.trim().to_lowercase();
        let matches = values
            .into_iter()
            .map(Into::into)
            .filter(|s: &String| !s.is_empty() && s.to_lowercase().contains(&query))
            .collect();
        Self {
            matches,
            rows: None,
        }
    }
}

#[derive(Default)]
pub(super) struct State {
    popup: PopupState,
    rows: Option<Tree>,
    choices: Rc<[String]>,
    query: String,
    focused: bool,
    composing: bool,
    changed: bool,
}

impl<'a, Message: Clone + 'a> TextField<'a, Message> {
    pub(super) fn diff_suggestions(&self, tree: &mut Tree) {
        let state = &mut tree.state.downcast_mut::<super::State>().suggestions;
        if !self.enabled || self.read_only || self.secure || self.suggestions.is_none() {
            *state = None;
            return;
        }
        let Some(state) = state else { return };
        if state.popup.accepted {
            tree.children[0]
                .state
                .downcast_mut::<InputState>()
                .move_cursor_to_end();
            state.popup.accepted = false;
            state.changed = false;
        } else if state.query != self.value {
            state.changed = true;
        }
        state.query.clone_from(&self.value);
    }

    pub(super) fn update_suggestions(
        &self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        focused: bool,
        shell: &mut Shell<'_, Message>,
    ) {
        let Some(options) = &self.suggestions else {
            return;
        };
        if !self.enabled || self.read_only || self.secure {
            return;
        }
        let state = tree
            .state
            .downcast_mut::<super::State>()
            .suggestions
            .get_or_insert_with(|| {
                let mut initial = State {
                    query: self.value.clone(),
                    ..State::default()
                };
                initial.popup.editable = true;
                Box::new(initial)
            });
        let popup = &mut state.popup;
        popup.synchronize();
        let enter = focused && !state.focused;
        state.focused = focused;
        // The IME owns candidate navigation until it finishes composing.
        if let Event::InputMethod(ime) = event {
            state.composing = matches!(ime,
                iced::advanced::input_method::Event::Preedit(text, _) if !text.is_empty());
        }
        if !focused || matches!(event, Event::Window(window::Event::Unfocused)) {
            state.composing = false;
        }
        let changed = std::mem::take(&mut state.changed);
        if !focused
            || state.composing
            || options.matches.is_empty()
            || matches!(event, Event::Window(window::Event::Unfocused))
        {
            if popup.open {
                popup.close(shell);
            }
            return;
        }
        let arrow = match event {
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(k @ (Named::ArrowDown | Named::ArrowUp)),
                ..
            }) => Some(*k),
            _ => None,
        };
        let clicked = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                | Event::Touch(iced::touch::Event::FingerPressed { .. })
        ) && cursor.is_over(layout.child(0).bounds());
        if !popup.open && (enter || changed || clicked || arrow.is_some()) {
            popup.show(crate::motion::now());
            state.rows = None;
            popup.initial_focus =
                arrow.map(|key| if key == Named::ArrowUp { usize::MAX } else { 0 });
            if arrow.is_some() {
                shell.capture_event();
            }
            shell.invalidate_layout();
            shell.request_redraw();
        }
    }

    pub(super) fn suggestions_overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let options = self.suggestions.as_mut()?;
        let state = tree
            .state
            .downcast_mut::<super::State>()
            .suggestions
            .as_mut()?;
        let popup = &mut state.popup;
        let anchor = layout.child(0).bounds() + translation;
        if options.matches.is_empty() || anchor.intersection(viewport).is_none() {
            popup.open = false;
            return None;
        }
        if !popup.presence.visible(popup.open) {
            return None;
        }
        // Never reuse a held row for a different completion after filtering.
        let fresh = options.rows.is_none();
        let handler = self.on_input.as_ref()?;
        let rows = options.rows.get_or_insert_with(|| {
            let matches = options.matches.clone();
            let handler = handler.clone();
            let style = self.typography.style(crate::TypeScale::BodyLarge);
            let items = crate::menu::choices::rows(
                matches.len(),
                (0..matches.len()).collect(),
                &self.typography,
                move |i| {
                    let matches = matches.clone();
                    let handler = handler.clone();
                    crate::Button::new(style.text(matches[i].clone()).width(Length::Fill))
                        .variant(crate::ButtonVariant::Text)
                        .radius(0.)
                        .padding([12, 16])
                        .palette(|theme| (Color::TRANSPARENT, theme.colors.on_surface))
                        .width(Length::Fill)
                        .on_press_with_maybe(Some(move || handler(matches[i].clone())))
                        .into()
                },
            );
            widget::container(widget::scrollable(items).width(Length::Fill))
                .padding([8, 0])
                .width(Length::Fill)
                .into()
        });
        if fresh && state.choices != options.matches {
            state.choices.clone_from(&options.matches);
            state.rows = None;
        }
        if fresh && let Some(tree) = &mut state.rows {
            tree.diff(&*rows);
        }
        let tree = state.rows.get_or_insert_with(|| Tree::new(&*rows));
        Some(overlay::Element::new(Box::new(Anchored {
            content: rows,
            tree,
            anchor,
            placement: Placement::BottomStart,
            width: anchor.width,
            max_height: 280.,
            gap: 4.,
            menu: Some(popup),
            close_when: None,
            labels: &[],
            reveal: None,
            surface: Some((crate::ShapeScale::Medium, 2)),
            plain_surface: true,
            leaf_rows: true,
            paper: crate::anchored::Paper::Default,
            linear_focus: false,
        })))
    }
}
