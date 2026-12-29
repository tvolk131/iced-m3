//! Geometry for the baseline capsule and its pointed tip.
use super::*;
pub(super) fn label_bounds(text: Size, bounds: Rectangle, x: f32, track_y: f32) -> Rectangle {
    let height = tokens::size::SLIDER_LABEL.max(text.height + 12.0);
    let width = (text.width + 8.0).max(height).min(bounds.width);
    Rectangle {
        x: (x - width / 2.0).clamp(bounds.x, (bounds.x + bounds.width - width).max(bounds.x)),
        y: track_y - tokens::size::SLIDER_STATE_LAYER / 2.0 - height,
        width,
        height,
    }
}
pub(super) fn draw_value_label<Message>(
    renderer: &mut Renderer,
    theme: &Theme,
    content: &Element<'_, Message>,
    tree: &Tree,
    text: Size,
    frame: Rectangle,
    pointer: f32,
    scale: f32,
    cursor: mouse::Cursor,
    clip: Rectangle,
) {
    use iced::Transformation;
    use iced::advanced::{
        Renderer as _,
        svg::{Handle, Renderer as _, Svg},
    };
    if scale <= 0.0 {
        return;
    }
    let Rectangle {
        x: left,
        y: top,
        width,
        height,
    } = frame;
    let origin = Point::new(left + width / 2.0, top + height);
    let transform = Transformation::translate(origin.x, origin.y)
        * Transformation::scale(scale)
        * Transformation::translate(-origin.x, -origin.y);
    // The renderer caches handles by content; quantization is unnecessary as
    // neither text nor geometry changes during the scale transition.
    let r = height / 2.0;
    let center = (pointer - left).clamp(width.min(20.0) / 2.0, width - width.min(20.0) / 2.0);
    let viewport_height = height + 6.0;
    let pointer_y = height - 4.2;
    let svg = format!(
        "<svg xmlns='http://www.w3.org/2000/svg' width='{width}' height='{viewport_height}'><path d='M {center} {} L {} {pointer_y} L {center} {} L {} {pointer_y} Z'/><rect width='{width}' height='{height}' rx='{r}'/></svg>",
        pointer_y - 9.8995,
        center + 9.8995,
        pointer_y + 9.8995,
        center - 9.8995
    );
    renderer.with_transformation(transform, |renderer| {
        renderer.draw_svg(
            Svg {
                handle: Handle::from_memory(svg.into_bytes()),
                color: Some(theme.colors.primary),
                rotation: iced::Radians(0.0),
                opacity: 1.0,
            },
            Rectangle::new(Point::new(left, top), Size::new(width, viewport_height)),
            clip,
        );
        let text_clip = Rectangle::new(
            Point::new(left + 4.0, top),
            Size::new((width - 8.0).max(0.0), height),
        );
        if let Some(text_clip) = text_clip.intersection(&clip) {
            content.as_widget().draw(
                tree,
                renderer,
                theme,
                &renderer::Style {
                    text_color: theme.colors.on_primary,
                },
                Layout::with_offset(
                    iced::Vector::new(
                        left + (width - text.width) / 2.0,
                        top + (height - text.height) / 2.0,
                    ),
                    &layout::Node::new(text),
                ),
                cursor,
                &text_clip,
            );
        }
    });
}
// Keep both values readable. Move the capsules outward while their pointers
// continue to identify the original handles; clip long labels in tiny hosts.
pub(super) fn separate_labels(labels: &mut [Rectangle; 2], bounds: Rectangle) {
    let gap = 4.0_f32.min(bounds.width);
    if labels[0].width + labels[1].width + gap > bounds.width {
        let available = (bounds.width - gap).max(0.0);
        let first = labels[0].width.min(available / 2.0);
        labels[0].width = first;
        labels[1].width = available - first;
    }
    let overlap = (labels[0].x + labels[0].width + gap - labels[1].x).max(0.0);
    labels[0].x = (labels[0].x - overlap / 2.0).max(bounds.x);
    labels[1].x = labels[1].x.max(labels[0].x + labels[0].width + gap);
    let overflow = (labels[1].x + labels[1].width - bounds.x - bounds.width).max(0.0);
    labels[1].x -= overflow;
    labels[0].x = (labels[0].x - overflow).max(bounds.x);
}
#[cfg(test)]
mod label_tests {
    use super::*;
    #[test]
    fn overlapping_capsules_remain_inside_narrow_and_edge_aligned_hosts() {
        for width in [0.0, 20.0, 60.0, 300.0] {
            for x in [0.0, 0.5, 1.0] {
                let bounds = Rectangle {
                    x: 30.0,
                    y: 0.0,
                    width,
                    height: 100.0,
                };
                let frame = label_bounds(Size::new(80.0, 16.0), bounds, 30.0 + width * x, 80.0);
                let mut frames = [frame; 2];
                separate_labels(&mut frames, bounds);
                assert!(
                    frames[0].x >= bounds.x
                        && frames[1].x + frames[1].width <= bounds.x + bounds.width + 0.001
                );
                assert!(frames[0].x + frames[0].width <= frames[1].x);
            }
        }
    }
}
