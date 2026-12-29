//! iced reconciles children by position. Keep a held press (and any open
//! submenu) only while the same logical action occupies that position.
use super::*;
use std::collections::HashSet;

#[derive(Clone, PartialEq)]
pub(crate) enum Identity {
    Key(String),
    Label(String),
    Ambiguous(widget::Id),
}

impl Identity {
    pub(crate) fn new(label: &str, key: Option<&str>, ambiguous: bool) -> Self {
        match key {
            Some(key) => Self::Key(key.to_owned()),
            None if ambiguous => Self::Ambiguous(widget::Id::unique()),
            None => Self::Label(label.to_owned()),
        }
    }
    pub(crate) fn guard<'a, Message: 'a>(
        self,
        content: impl Into<Element<'a, Message>>,
    ) -> Element<'a, Message> {
        Element::new(Guard {
            id: self,
            content: content.into(),
        })
    }
}

/// Without a caller-supplied key, a repeated label cannot identify a row.
pub(crate) fn duplicates<'a>(labels: impl Iterator<Item = &'a str>) -> HashSet<&'a str> {
    let mut seen = HashSet::with_capacity(labels.size_hint().0);
    labels.filter(|s| !seen.insert(*s)).collect()
}

struct Guard<'a, Message> {
    id: Identity,
    content: Element<'a, Message>,
}
impl<Message> Widget<Message, Theme, Renderer> for Guard<'_, Message> {
    crate::widget_delegate::delegate!(
        Message,
        content,
        [
            children,
            size,
            layout,
            operate,
            update,
            draw,
            mouse_interaction,
            overlay
        ]
    );
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Identity>()
    }
    fn state(&self) -> tree::State {
        tree::State::new(self.id.clone())
    }
    fn diff(&self, tree: &mut Tree) {
        let previous = tree.state.downcast_mut::<Identity>();
        if *previous == self.id {
            tree.children[0].diff(&self.content);
        } else {
            *previous = self.id.clone();
            tree.children[0] = Tree::new(&self.content);
        }
    }
}
