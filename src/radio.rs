//! Controlled, mutually exclusive choices with Material circular state layers.
use crate::{Element, checkbox::Checkbox};
use iced::Length;
use std::rc::Rc;

/// See the [rendered examples](crate::guide::components::radio) for appearance variants and interaction.
pub struct Radio<'a, Value, Message> {
    control: Checkbox<'a, Message>,
    value: Value,
}

/// Select one value. Selecting the current value produces no message.
#[cfg_attr(iced_m3_doc_media, doc = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/generated/radio-primary.md")))]
pub fn radio<'a, Value: PartialEq, Message>(
    label: impl iced::widget::text::IntoFragment<'a>,
    value: Value,
    selected: Option<Value>,
) -> Radio<'a, Value, Message> {
    Radio {
        control: crate::checkbox(selected.as_ref() == Some(&value))
            .into_radio()
            .label(label),
        value,
    }
}
impl<'a, Value: Clone + 'a, Message: 'a> Radio<'a, Value, Message> {
    pub(crate) fn with_typography(mut self, typography: crate::Typography) -> Self {
        self.control = self.control.with_typography(typography);
        self
    }
    pub fn on_select(mut self, handler: impl Fn(Value) -> Message + 'a) -> Self {
        let value = self.value.clone();
        self.control = self.control.on_toggle(move |_| handler(value.clone()));
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.control = self.control.disabled(disabled);
        self
    }
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.control = self.control.width(width);
        self
    }
}
impl<'a, Value: 'a, Message: 'a> From<Radio<'a, Value, Message>> for Element<'a, Message> {
    fn from(radio: Radio<'a, Value, Message>) -> Self {
        radio.control.into()
    }
}

#[derive(Clone, Debug)]
pub struct RadioOption<Value> {
    pub value: Value,
    pub label: String,
    pub disabled: bool,
}
impl<Value> RadioOption<Value> {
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
pub struct RadioGroup<'a, Value, Message> {
    typography: crate::Typography,
    options: Vec<RadioOption<Value>>,
    selected: Option<Value>,
    on_select: Option<Rc<dyn Fn(Value) -> Message + 'a>>,
    disabled: bool,
    width: Length,
    spacing: f32,
}
/// A single Tab stop. Arrow keys move and select, wrapping past disabled choices.
/// Without an enabled selection, Tab enters at the first enabled choice and
/// Shift+Tab at the last. Entry alone never selects a value.
///
/// See the [component showcase](crate::guide::components::radio) for rendered family examples.
pub fn radio_group<'a, Value, Message>(
    options: impl IntoIterator<Item = RadioOption<Value>>,
    selected: Option<Value>,
) -> RadioGroup<'a, Value, Message> {
    RadioGroup {
        typography: crate::Typography::default(),
        options: options.into_iter().collect(),
        selected,
        on_select: None,
        disabled: false,
        width: Length::Shrink,
        spacing: 0.0,
    }
}
impl<'a, Value, Message> RadioGroup<'a, Value, Message> {
    pub(crate) fn with_typography(mut self, typography: crate::Typography) -> Self {
        self.typography = typography;
        self
    }
    pub fn on_select(mut self, handler: impl Fn(Value) -> Message + 'a) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }
    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing.max(0.0);
        self
    }
}
impl<'a, Value: Clone + PartialEq + 'a, Message: 'a> From<RadioGroup<'a, Value, Message>>
    for Element<'a, Message>
{
    fn from(group: RadioGroup<'a, Value, Message>) -> Self {
        let handler = group.on_select.filter(|_| !group.disabled);
        // Focus traversal indexes enabled controls only. Keep the same order
        // for keyboard selection without constructing messages during layout.
        let mut enabled = Vec::with_capacity(group.options.len());
        let content =
            iced::widget::Column::with_children(group.options.into_iter().map(|option| {
                let mut choice = radio(option.label, option.value, group.selected.clone())
                    .with_typography(group.typography.clone());
                if !option.disabled
                    && let Some(on_select) = &handler
                {
                    let on_select = Rc::clone(on_select);
                    choice = choice.on_select(move |value| on_select(value));
                    enabled.push(choice.value);
                }
                choice.control.width(group.width).into()
            }))
            .spacing(group.spacing)
            .width(group.width);
        let selected = enabled
            .iter()
            .position(|value| Some(value) == group.selected.as_ref());
        crate::focus::radio_group(content, selected, move |index| {
            let value = enabled.get(index)?;
            if Some(value) == group.selected.as_ref() {
                return None;
            }
            handler.as_ref().map(|on_select| on_select(value.clone()))
        })
    }
}
