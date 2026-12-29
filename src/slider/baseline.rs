//! The original circular thumb and pointed value labels.
use super::*;
use iced::advanced::Renderer as _;

impl Scale {
    // A single slider has an active start. A range slider may have inactive
    // track at both ends. The handles are ordered in track coordinates.
    fn draw_marks(
        &self,
        track: Rectangle,
        handles: &[f32],
        enabled: bool,
        theme: &Theme,
        quad: &mut impl FnMut(Rectangle, f32, iced::Color),
    ) {
        let c = theme.colors;
        let thumb = tokens::size::SLIDER_THUMB / 2.0;
        let stop = tokens::size::SLIDER_STOP;
        let left = track.x;
        let right = track.x + track.width;
        let first = handles[0];
        let last = handles[handles.len() - 1];
        let start_stop = enabled && handles.len() == 2 && first - left >= thumb + stop;
        let end_stop = enabled && right - last >= thumb + stop;
        let mut dot = |x, diameter: f32, color| {
            let radius = diameter / 2.0;
            quad(
                Rectangle::new(
                    Point::new(x - radius, track.y - radius),
                    Size::new(diameter, diameter),
                ),
                radius,
                color,
            );
        };
        if start_stop {
            dot(left + stop / 2.0, stop, c.on_secondary_container);
        }
        if end_stop {
            dot(right - stop / 2.0, stop, c.on_secondary_container);
        }
        for t in self.tick_fractions(track.width, 4.) {
            let x = left + t * track.width;
            if handles
                .iter()
                .any(|handle| (x - handle).abs() <= thumb + 1.0)
                || (start_stop && x - left <= stop + 1.0)
                || (end_stop && right - x <= stop + 1.0)
            {
                continue;
            }
            let color = if !enabled {
                alpha(c.on_surface, 0.38)
            } else if (handles.len() == 1 || x > first) && x < last {
                c.on_primary
            } else {
                c.on_surface_variant
            };
            dot(x, 2.0, color);
        }
    }
}

impl<'a, Message: 'a, const N: usize> Control<'a, Message, N> {
    pub(super) fn draw_baseline(&self, view: &View<'_, N>, renderer: &mut Renderer, theme: &Theme) {
        let View {
            state,
            axis,
            positions: xs,
            clip,
            ..
        } = *view;
        let track = Rectangle::new(
            Point::new(axis.start, axis.center),
            Size::new(axis.span, 0.),
        );
        let enabled = self.enabled();
        let c = theme.colors;
        let thumb = tokens::size::SLIDER_THUMB / 2.0;
        let rail = tokens::size::SLIDER_TRACK / 2.0;
        let active = if enabled {
            c.primary
        } else {
            alpha(c.on_surface, 0.38)
        };
        let inactive = if enabled {
            c.surface_container_highest
        } else {
            alpha(c.on_surface, 0.12)
        };

        for (i, handle) in state.handles.iter().enumerate() {
            let focus = &handle.focus;
            if enabled && focus.focused && focus.visible {
                renderer.fill_quad(
                    renderer::Quad {
                        bounds: Rectangle::new(
                            Point::new(xs[i] - 22.0, track.y - 22.0),
                            Size::new(44.0, 44.0),
                        ),
                        border: Border {
                            color: c.primary,
                            width: 2.0,
                            radius: 22.0.into(),
                        },
                        ..Default::default()
                    },
                    iced::Color::TRANSPARENT,
                );
            }
        }
        if enabled {
            for i in state.paint_order() {
                crate::elevation::draw(
                    renderer,
                    theme,
                    Rectangle::new(
                        Point::new(xs[i] - thumb, track.y - thumb),
                        Size::new(thumb * 2.0, thumb * 2.0),
                    ),
                    thumb.into(),
                    1.0,
                    clip,
                    &state.handles[i].shadow,
                );
            }
        }
        let mut quad = |area: Rectangle, radius: f32, color| {
            renderer.fill_quad(
                renderer::Quad {
                    bounds: area,
                    border: Border {
                        radius: radius.into(),
                        ..Default::default()
                    },
                    ..Default::default()
                },
                color,
            )
        };
        let mut segment = |left, width: f32, color| {
            quad(
                Rectangle {
                    x: left,
                    y: track.y - rail,
                    width: width.max(0.0),
                    height: tokens::size::SLIDER_TRACK,
                },
                rail,
                color,
            );
        };
        if N == 1 {
            segment(track.x, xs[0] - track.x - thumb, active);
            segment(
                xs[0] + thumb,
                track.x + track.width - xs[0] - thumb,
                inactive,
            );
        } else {
            segment(track.x, xs[0] - thumb - track.x, inactive);
            segment(xs[0] + thumb, xs[1] - thumb - (xs[0] + thumb), active);
            segment(
                xs[1] + thumb,
                track.x + track.width - (xs[1] + thumb),
                inactive,
            );
        }
        self.scale.draw_marks(track, xs, enabled, theme, &mut quad);
        for i in state.paint_order() {
            let x = xs[i];
            let halo = tokens::size::SLIDER_STATE_LAYER / 2.0;
            if enabled {
                let area = Rectangle::new(
                    Point::new(x - halo, track.y - halo),
                    Size::new(halo * 2.0, halo * 2.0),
                );
                quad(
                    area,
                    halo,
                    alpha(
                        c.primary,
                        if state.handles[i].focus.focused && state.handles[i].focus.visible {
                            tokens::state::FOCUS
                        } else {
                            state.handles[i].hover.value
                        },
                    ),
                );
                quad(
                    area,
                    halo,
                    alpha(
                        c.primary,
                        state.handles[i].press.value * tokens::state::PRESSED,
                    ),
                );
            }
            // Coincident disabled handles must not compound their translucent fills.
            if i == state.last_active || xs[0] != xs[1] {
                quad(
                    Rectangle::new(
                        Point::new(x - thumb, track.y - thumb),
                        Size::new(thumb * 2.0, thumb * 2.0),
                    ),
                    thumb,
                    active,
                );
            }
        }
        if N == 2 && enabled && (xs[1] - xs[0]).abs() < thumb * 2.0 {
            let x = xs[state.last_active];
            renderer.fill_quad(
                renderer::Quad {
                    bounds: Rectangle::new(
                        Point::new(x - thumb, track.y - thumb),
                        Size::new(thumb * 2.0, thumb * 2.0),
                    ),
                    border: Border {
                        color: c.on_primary,
                        width: 1.0,
                        radius: thumb.into(),
                    },
                    ..Default::default()
                },
                iced::Color::TRANSPARENT,
            );
        }

        if let Some(bubbles) = self.bubbles.get().filter(|_| enabled && self.labeled) {
            let layout = view.layout;
            let bounds = layout.bounds();
            let mut frames = [Rectangle::default(); 2];
            for i in 0..N {
                frames[i] =
                    labels::label_bounds(layout.child(i).bounds().size(), bounds, xs[i], track.y);
            }
            if N == 2 && state.handles.iter().all(|h| h.label.value > 0.) {
                labels::separate_labels(&mut frames, bounds);
            }
            for i in state.paint_order() {
                labels::draw_value_label(
                    renderer,
                    theme,
                    &bubbles[i],
                    &view.tree.children[i],
                    layout.child(i).bounds().size(),
                    frames[i],
                    xs[i],
                    state.handles[i].label.value,
                    view.cursor,
                    clip,
                );
            }
        }
    }
}
