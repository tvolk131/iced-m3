//! One scale for incoming values, clicks, drags, keys, ticks and labels.
use std::ops::RangeInclusive;

pub(super) struct Scale {
    pub range: RangeInclusive<f32>,
    pub step: Option<f32>,
    pub ticks: bool,
}

impl Scale {
    pub(super) fn snap(&self, value: f32) -> f32 {
        if !self.valid() {
            return 0.;
        }
        // Keep a controlled value in its original units. A round trip through
        // a normalized f32 can change the stationary end of a wide range.
        let min = *self.range.start();
        let max = *self.range.end();
        self.nearest(f64::from(value.max(min).min(max)))
    }
    pub(super) fn valid(&self) -> bool {
        self.range.start().is_finite()
            && self.range.end().is_finite()
            && self.range.end() > self.range.start()
    }
    pub(super) fn label(&self, value: f32) -> String {
        // The shortest decimal spellings of the origin and step describe the
        // grid. Using the snapped value alone would expose e.g. 0.50100005.
        let places = |n: f32| {
            n.to_string()
                .split_once('.')
                .map_or(0, |(_, f)| f.len() as i32)
        };
        let precision = self
            .step
            .map_or(2, |step| places(*self.range.start()).max(places(step)));
        // f64 keeps the decimal factor finite even for subnormal f32 steps.
        let factor = 10_f64.powi(precision);
        let rounded = ((f64::from(value) * factor).round_ties_even() / factor) as f32;
        // The maximum can be off-grid. Never round two distinct stops onto
        // the same label, even if the final interval is only one f32 apart.
        let label =
            if self.step.is_some() && (value == *self.range.end() || self.snap(rounded) != value) {
                value
            } else {
                rounded
            };
        if label == 0. {
            "0".into()
        } else {
            label.to_string()
        }
    }

    // Skip dense marks before iterating. Pointer and keyboard snapping stay active.
    pub(super) fn tick_fractions(&self, span: f32, spacing: f32) -> impl Iterator<Item = f32> {
        let min = f64::from(*self.range.start());
        let step = f64::from(self.step.unwrap_or(0.));
        let count = ((f64::from(*self.range.end()) - min) / step).floor();
        let ticks = if self.ticks
            && self.valid()
            && step > 0.
            && span.is_finite()
            // An unbounded parent can supply a very large finite extent.
            && count <= f64::from(span / spacing).min(16_384.)
        {
            (count as u32).saturating_add(1)
        } else {
            0
        };
        (0..ticks).map(move |i| self.fraction((min + f64::from(i) * step) as f32))
    }
    pub(super) fn keyboard_value(
        &self,
        value: f32,
        key: iced::keyboard::key::Named,
    ) -> Option<f32> {
        use iced::keyboard::key::Named;
        let delta = match key {
            Named::ArrowLeft | Named::ArrowDown => -1.0,
            Named::ArrowRight | Named::ArrowUp => 1.0,
            Named::PageDown => -10.0,
            Named::PageUp => 10.0,
            Named::Home => return Some(*self.range.start()),
            Named::End => return Some(*self.range.end()),
            _ => return None,
        };
        let min = f64::from(*self.range.start());
        let max = f64::from(*self.range.end());
        let span = max - min;
        let value = f64::from(value);
        let Some(step) = self.step.map(f64::from) else {
            return Some((value + span * delta / 100.0).clamp(min, max) as f32);
        };

        // The maximum is an extra stop after a short final interval. Compare
        // in f32 so a rounded endpoint (e.g. 3 * 0.1) isn't counted twice.
        let index = if value == max {
            let last = (span / step).floor();
            if (min + last * step) as f32 == *self.range.end() {
                last
            } else {
                last + 1.0
            }
        } else {
            ((value - min) / step).round()
        };
        Some((min + (index + delta) * step).clamp(min, max) as f32)
    }
    pub(super) fn fraction(&self, value: f32) -> f32 {
        if !self.valid() || value.is_nan() {
            return 0.0;
        }
        (((value as f64 - *self.range.start() as f64)
            / (*self.range.end() as f64 - *self.range.start() as f64))
            .clamp(0.0, 1.0)) as f32
    }
    pub(super) fn value_at(&self, fraction: f32) -> f32 {
        let min = *self.range.start() as f64;
        let max = *self.range.end() as f64;
        let fraction = fraction.clamp(0.0, 1.0) as f64;
        if fraction == 1.0 {
            return max as f32;
        }
        self.nearest(min + (max - min) * fraction)
    }
    fn nearest(&self, mut value: f64) -> f32 {
        let min = f64::from(*self.range.start());
        let max = f64::from(*self.range.end());
        if let Some(step) = self.step {
            let step = f64::from(step);
            let nearest = min + ((value - min) / step).round() * step;
            value = if max - value <= (value - nearest).abs() {
                max
            } else {
                nearest
            };
        }
        value.clamp(min, max) as f32
    }
}
