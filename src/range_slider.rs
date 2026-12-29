//! A controlled pair of ordered handles on the shared [slider](mod@crate::slider) scale.
use crate::slider::Control;
use std::ops::RangeInclusive;

/// See the [rendered examples](crate::guide::components::range_slider).
pub struct RangeSlider<'a, Message> {
    pub(crate) inner: Control<'a, Message, 2>,
}

/// Endpoints are ordered, clamped and snapped. Invalid domains are inert.
/// NaN values fall back to the minimum. Handles meet but never cross.
#[cfg_attr(iced_m3_doc_media, doc = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/generated/range_slider-primary.md")))]
pub fn range_slider<'a, Message>(
    range: RangeInclusive<f32>,
    values: (f32, f32),
) -> RangeSlider<'a, Message> {
    RangeSlider {
        inner: Control::new(range, [values.0, values.1]),
    }
}

impl<'a, Message> RangeSlider<'a, Message> {
    pub fn on_change(mut self, callback: impl Fn((f32, f32)) -> Message + 'a) -> Self {
        self.inner.on_change = Some(Box::new(move |[lower, upper]| callback((lower, upper))));
        self
    }
    /// Set the bubble text for the lower and upper handles.
    pub fn value_labels(mut self, lower: impl Into<String>, upper: impl Into<String>) -> Self {
        self.inner.labels = Some([lower.into(), upper.into()]);
        self.labeled(true)
    }
}
