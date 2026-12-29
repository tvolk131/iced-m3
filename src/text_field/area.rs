//! An application-owned iced editor inside the same field frame as a single line.
use super::*;
use iced::widget::text_editor;
use unicode_segmentation::UnicodeSegmentation;

pub(super) type EditorState = text_editor::State<text::highlighter::PlainText>;

pub(super) struct Area<'a, Message> {
    pub editor: Element<'a, Message>,
    pub min_lines: usize,
    pub max_lines: usize,
}

/// Multiline field. Keep the content in your model and call
/// [`Content::perform`](text_editor::Content::perform) on each received action,
/// including navigation, selection and scroll actions.
pub struct TextArea<'a, Message> {
    frame: TextField<'a, Message>,
    content: &'a text_editor::Content,
    handler: Option<Box<dyn Fn(text_editor::Action) -> Message + 'a>>,
    id: Option<widget::Id>,
    min_lines: usize,
    max_lines: usize,
}

/// A growing editor with three to eight visible lines by default.
pub fn text_area<'a, Message: Clone + 'a>(
    label: &str,
    content: &'a text_editor::Content,
) -> TextArea<'a, Message> {
    let mut frame = text_field(label, "");
    frame.populated = !content.is_empty();
    TextArea {
        frame,
        content,
        handler: None,
        id: None,
        min_lines: 3,
        max_lines: 8,
    }
}

impl<'a, Message: Clone + 'a> TextArea<'a, Message> {
    pub(crate) fn with_typography(mut self, typography: crate::Typography) -> Self {
        self.frame.typography = typography;
        self
    }
    pub fn recipe(mut self, recipe: crate::Recipe) -> Self {
        self.frame.recipe = recipe;
        self
    }
    pub fn variant(mut self, variant: TextFieldVariant) -> Self {
        self.frame.variant = variant;
        self
    }
    /// Grow with wrapped content. Use an equal minimum and maximum for fixed height.
    pub fn lines(mut self, range: std::ops::RangeInclusive<usize>) -> Self {
        self.min_lines = (*range.start()).max(1);
        self.max_lines = (*range.end()).max(self.min_lines);
        self
    }
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.frame.width = width.into();
        self
    }
    pub fn id(mut self, id: impl Into<widget::Id>) -> Self {
        self.id = Some(id.into());
        self
    }
    pub fn font(mut self, font: iced::Font) -> Self {
        self.frame.font = Some(font);
        self
    }
    pub fn on_action(mut self, handler: impl Fn(text_editor::Action) -> Message + 'a) -> Self {
        self.handler = Some(Box::new(handler));
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.frame.disabled = disabled;
        self
    }
    pub fn supporting_text(mut self, text: impl Into<String>) -> Self {
        self.frame.supporting = Some(text.into());
        self
    }
    pub fn error(mut self, text: impl Into<String>) -> Self {
        self.frame.supporting = Some(text.into());
        self.frame.error = true;
        self
    }
    /// Show a soft character limit. Each newline counts as one character.
    pub fn character_counter(mut self, limit: usize) -> Self {
        let count = self
            .content
            .lines()
            .map(|line| line.text.graphemes(true).count())
            .sum::<usize>()
            + self.content.line_count().saturating_sub(1);
        self.frame.counter = Some((count, limit));
        self
    }
}

impl<'a, Message: Clone + 'a> From<TextArea<'a, Message>> for Element<'a, Message> {
    fn from(area: TextArea<'a, Message>) -> Self {
        let mut frame = area.frame;
        let body = frame.body_style();
        frame.enabled = !frame.disabled && area.handler.is_some();
        let enabled = frame.enabled;
        let mut editor = widget::text_editor(area.content)
            .font(frame.font.unwrap_or(body.font))
            .size(body.size)
            .line_height(text::LineHeight::Absolute(body.line_height.into()))
            .padding(frame.input_padding(0., 0.))
            .wrapping(text::Wrapping::WordOrGlyph)
            .style(move |theme: &Theme, _| {
                let c = theme.colors;
                text_editor::Style {
                    background: Color::TRANSPARENT.into(),
                    border: Border::default(),
                    placeholder: c.on_surface_variant,
                    value: if enabled {
                        c.on_surface
                    } else {
                        alpha(c.on_surface, 0.38)
                    },
                    selection: c.primary_container,
                }
            });
        if let Some(id) = area.id {
            editor = editor.id(id);
        }
        if let Some(handler) = area.handler.filter(|_| enabled) {
            editor = editor.on_action(handler);
        }
        frame.area = Some(Box::new(Area {
            editor: editor.into(),
            min_lines: area.min_lines,
            max_lines: area.max_lines,
        }));
        frame.into()
    }
}
