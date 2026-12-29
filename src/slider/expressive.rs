//! Narrow handles, split tracks and single active value indicators.
use super::*;
use crate::ShapeScale;
use iced::{Color, advanced::Renderer as _, border::Radius};

const HANDLE_GAP: f32 = 6.;
const CENTER_GAP: f32 = 4.;
const STOP_INSET: f32 = 6.;
const STOP: f32 = tokens::size::SLIDER_STOP;

#[derive(Clone, Copy)]
struct Segment {
    start: f32,
    end: f32,
    active: bool,
}

impl Segment {
    fn new(start: f32, end: f32, active: bool) -> Self {
        Self { start, end, active }
    }

    fn contains(self, x: f32, padding: f32) -> bool {
        x >= self.start + padding && x <= self.end - padding
    }
}

fn fill(renderer: &mut Renderer, bounds: Rectangle, radius: impl Into<Radius>, color: Color) {
    renderer.fill_quad(
        renderer::Quad {
            bounds,
            border: Border {
                radius: radius.into(),
                ..Default::default()
            },
            ..Default::default()
        },
        color,
    );
}

impl SliderSize {
    fn radius(self, theme: &Theme) -> f32 {
        theme
            .shapes
            .radius(match self {
                Self::ExtraSmall | Self::Small => ShapeScale::Small,
                Self::Medium => ShapeScale::Medium,
                Self::Large => ShapeScale::Large,
                Self::ExtraLarge => ShapeScale::ExtraLarge,
            })
            .min(self.track_height() / 2.)
    }
}

impl<const N: usize> View<'_, N> {
    fn handle_width(&self, index: usize) -> f32 {
        4. - 2. * self.state.handles[index].press.value.clamp(0., 1.)
    }
    // The gap follows the moving edge of the handle. A centered slider also
    // keeps a small, fixed break at the midpoint, even when the two gaps meet.
    fn segments(&self, centered: bool) -> [Segment; 3] {
        let first = self.axis.start;
        let last = first + self.axis.span;
        let p = self.positions[0];
        let gap = |i| HANDLE_GAP + self.handle_width(i) / 2.;
        let from = p - gap(0);
        let to = p + gap(0);
        let mid = first + self.axis.span / 2.;
        let lower = mid - CENTER_GAP / 2.;
        let upper = mid + CENTER_GAP / 2.;
        if N == 2 {
            let q = self.positions[1];
            [
                Segment::new(first, from, false),
                Segment::new(to, q - gap(1), true),
                Segment::new(q + gap(1), last, false),
            ]
        } else if centered && p < mid {
            [
                Segment::new(first, from, false),
                Segment::new(to, lower, true),
                Segment::new(upper.max(to), last, false),
            ]
        } else if centered {
            [
                Segment::new(first, lower.min(from), false),
                Segment::new(upper, from, true),
                Segment::new(to, last, false),
            ]
        } else {
            [
                Segment::new(first, from, true),
                Segment::new(to, last, false),
                Segment::new(last, last, false),
            ]
        }
    }

    fn draw_track(
        &self,
        segment: Segment,
        size: SliderSize,
        enabled: bool,
        renderer: &mut Renderer,
        theme: &Theme,
    ) {
        let length = segment.end - segment.start;
        if length <= 0. {
            return;
        }
        let axis = self.axis;
        let c = theme.colors;
        let color = match (enabled, segment.active) {
            (true, true) => c.primary,
            (true, false) => c.secondary_container,
            (false, true) => alpha(c.on_surface, 0.38),
            (false, false) => alpha(c.on_surface, 0.12),
        };
        // Short end segments progressively lose their outer rounding.
        let outer = size.radius(theme).min(length / 2.);
        let inner = 2.0_f32.min(length / 2.);
        let start = if segment.start == axis.start {
            outer
        } else {
            inner
        };
        let end = if segment.end == axis.start + axis.span {
            outer
        } else {
            inner
        };
        let radius = if axis.vertical {
            Radius {
                top_left: end,
                top_right: end,
                bottom_left: start,
                bottom_right: start,
            }
        } else {
            Radius {
                top_left: start,
                top_right: end,
                bottom_left: start,
                bottom_right: end,
            }
        };
        fill(
            renderer,
            axis.area(segment.start, segment.end, size.track_height()),
            radius,
            color,
        );
    }

    fn draw_handles(
        &self,
        size: SliderSize,
        enabled: bool,
        renderer: &mut Renderer,
        theme: &Theme,
    ) {
        let color = if enabled {
            theme.colors.primary
        } else {
            alpha(theme.colors.on_surface, 0.38)
        };
        for i in self.state.paint_order() {
            if i != self.state.last_active && self.positions[0] == self.positions[1] {
                continue;
            }
            let at = self.positions[i];
            let width = self.handle_width(i);
            let height = size.handle_height();
            let focus = &self.state.handles[i].focus;
            if enabled && focus.focused && focus.visible {
                renderer.fill_quad(
                    renderer::Quad {
                        bounds: self.axis.area(at - 10., at + 10., height + 20.),
                        border: Border {
                            radius: 10.0.into(),
                            width: 4.,
                            color: theme.colors.secondary,
                        },
                        ..Default::default()
                    },
                    Color::TRANSPARENT,
                );
            }
            fill(
                renderer,
                self.axis.area(at - width / 2., at + width / 2., height),
                width / 2.,
                color,
            );
        }
    }
}

impl<'a, Message: 'a, const N: usize> Control<'a, Message, N> {
    pub(super) fn draw_expressive(
        &self,
        view: &View<'_, N>,
        renderer: &mut Renderer,
        theme: &Theme,
    ) {
        let enabled = self.enabled();
        let size = self.slider_size();
        let segments = view.segments(self.centered);
        for segment in segments {
            view.draw_track(segment, size, enabled, renderer, theme);
        }
        let icon = self.draw_icon(view, &segments, renderer, theme);
        self.draw_stops(view.axis, &segments, icon, renderer, theme);
        view.draw_handles(size, enabled, renderer, theme);
        if self.labeled && enabled {
            self.draw_indicator(view, renderer, theme);
        }
    }

    fn draw_icon(
        &self,
        view: &View<'_, N>,
        segments: &[Segment; 3],
        renderer: &mut Renderer,
        theme: &Theme,
    ) -> Option<Rectangle> {
        let size = self.icon_size()?;
        let icon = self.icon.as_ref()?;
        let padding = if size > 24. { 8. } else { 5. };
        let (at, active) = if segments[0].end - segments[0].start >= size + 2. * padding {
            (segments[0].start + padding + size / 2., true)
        } else if segments[1].end - segments[1].start >= size + 20. {
            (segments[1].start + 8. + size / 2., false)
        } else {
            return None;
        };
        let slot = view.axis.area(at - size / 2., at + size / 2., size);
        let id = if self.labeled { N } else { 0 };
        let color = if !self.enabled() {
            alpha(theme.colors.on_surface, 0.38)
        } else if active {
            theme.colors.on_primary
        } else {
            theme.colors.on_secondary_container
        };
        if let Some(clip) = slot.intersection(&view.clip) {
            let layout = view.layout.child(id);
            let offset = slot.center() - layout.bounds().center();
            renderer.with_layer(clip, |renderer| {
                renderer.with_translation(offset, |renderer| {
                    icon.as_widget().draw(
                        &view.tree.children[id],
                        renderer,
                        theme,
                        &renderer::Style { text_color: color },
                        layout,
                        mouse::Cursor::Unavailable,
                        &(clip - offset),
                    );
                })
            });
        }
        Some(slot)
    }

    fn draw_stops(
        &self,
        axis: Axis,
        segments: &[Segment; 3],
        icon: Option<Rectangle>,
        renderer: &mut Renderer,
        theme: &Theme,
    ) {
        let enabled = self.enabled();
        let mut dot = |at, active| {
            let color = match (enabled, active) {
                (true, true) => theme.colors.on_primary,
                (true, false) => theme.colors.on_secondary_container,
                (false, true) => alpha(theme.colors.inverse_on_surface, 0.38),
                (false, false) => alpha(theme.colors.on_surface, 0.38),
            };
            let area = axis.area(at - STOP / 2., at + STOP / 2., STOP);
            if !icon.is_some_and(|icon| icon.expand(2.).intersects(&area)) {
                fill(renderer, area, STOP / 2., color);
            }
        };
        let first = axis.start + STOP_INSET;
        let last = axis.start + axis.span - STOP_INSET;
        let mut ticks = self.scale.tick_fractions(axis.span, 8.).peekable();
        let stepped = ticks.peek().is_some();
        for segment in segments {
            if (stepped || !segment.active)
                && segment.contains(first, STOP / 2.)
                && segment.start == axis.start
            {
                dot(first, segment.active);
            }
            if (stepped || !segment.active)
                && segment.contains(last, STOP / 2.)
                && segment.end == axis.start + axis.span
            {
                dot(last, segment.active);
            }
        }
        for t in ticks {
            let at = axis.start + t * axis.span;
            if at <= first + STOP || at >= last - STOP {
                continue;
            }
            if let Some(s) = segments.iter().find(|s| s.contains(at, STOP / 2. + 1.)) {
                dot(at, s.active);
            }
        }
    }

    fn draw_indicator(&self, view: &View<'_, N>, renderer: &mut Renderer, theme: &Theme) {
        use iced::Transformation;
        let i = view.state.last_active;
        let handle = &view.state.handles[i];
        let scale = handle.label.value.clamp(0., 1.);
        if scale <= 0. {
            return;
        }
        let text = view.layout.child(i).bounds().size();
        let bounds = view.layout.bounds();
        let point = view.axis.point(view.positions[i]);
        let height = self.label_height();
        let width = (text.width + 32.).max(48.);
        let offset = self.slider_size().handle_height() / 2.
            + 4.
            + if handle.focus.focused && handle.focus.visible {
                10.
            } else {
                0.
            };
        let (frame, origin) = if view.axis.vertical {
            let left = point.x + offset;
            let top = (point.y - height / 2.)
                .clamp(bounds.y, bounds.y + (bounds.height - height).max(0.));
            let width = width.min(bounds.x + bounds.width - left);
            (
                Rectangle::new(Point::new(left, top), Size::new(width, height)),
                Point::new(left, point.y),
            )
        } else {
            let width = width.min(bounds.width);
            let left =
                (point.x - width / 2.).clamp(bounds.x, bounds.x + (bounds.width - width).max(0.));
            let bottom = point.y - offset;
            (
                Rectangle::new(Point::new(left, bottom - height), Size::new(width, height)),
                Point::new(point.x, bottom),
            )
        };
        if frame.width < 16. {
            return;
        }
        let transform = Transformation::translate(origin.x, origin.y)
            * Transformation::scale(scale)
            * Transformation::translate(-origin.x, -origin.y);
        renderer.with_transformation(transform, |r| {
            fill(
                r,
                frame,
                (frame.height / 2.).min(frame.width / 2.),
                theme.colors.inverse_surface,
            );
            let inset = 8.0_f32.min(frame.width / 2.);
            let label = Rectangle {
                x: frame.x + inset,
                width: frame.width - inset * 2.,
                ..frame
            };
            if let Some(clip) = label.intersection(&view.clip) {
                let offset = iced::Vector::new(
                    frame.center_x() - text.width / 2.,
                    frame.center_y() - text.height / 2.,
                );
                self.bubbles.get().unwrap()[i].as_widget().draw(
                    &view.tree.children[i],
                    r,
                    theme,
                    &renderer::Style {
                        text_color: theme.colors.inverse_on_surface,
                    },
                    Layout::with_offset(offset, &layout::Node::new(text)),
                    view.cursor,
                    &clip,
                );
            }
        });
    }
}
