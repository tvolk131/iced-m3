//! Closed select reconstruction and the cost deferred to the first open.
use super::*;
use iced::advanced::{layout, widget::Tree};

fn choices(count: usize, selected: usize) -> Element<'static, usize> {
    crate::select(
        "Choose",
        (0..count).map(|i| {
            crate::SelectOption::new(
                i,
                match i {
                    0 => "First option",
                    1 => "Draft",
                    _ => "Item",
                },
            )
        }),
        Some(selected),
    )
    .on_select(std::convert::identity)
    .into()
}

fn nodes(tree: &Tree) -> usize {
    1 + tree.children.iter().map(nodes).sum::<usize>()
}

fn closed_nodes(count: usize) -> usize {
    let renderer = cpu_renderer();
    let mut tree = Tree::empty();
    for selected in [1, 2] {
        let mut view = choices(count, selected);
        tree.diff(&view);
        // A tree observed before layout misses deferred menu row construction.
        let bounds = Size::new(320., 480.);
        let node = view.as_widget_mut().layout(
            &mut tree,
            &renderer,
            &layout::Limits::new(Size::ZERO, bounds),
        );
        assert!(
            view.as_widget_mut()
                .overlay(
                    &mut tree,
                    iced::advanced::Layout::new(&node),
                    &renderer,
                    &Rectangle::with_size(bounds),
                    iced::Vector::ZERO
                )
                .is_none()
        );
    }
    nodes(&tree)
}

fn median(samples: &mut [f64]) -> f64 {
    samples.sort_by(f64::total_cmp);
    let mid = samples.len() / 2;
    (samples[mid - 1] + samples[mid]) / 2.
}

fn sample(gpu: Option<&Gpu>, count: usize, scale: f32) {
    let size = Size::new((320. * scale) as u32, (480. * scale) as u32);
    let viewport = graphics::Viewport::with_physical_size(size, scale);
    let (mut renderer, mut target) = Target::new(gpu, size);
    let theme = Theme::light().reduced_motion(true);
    let style = renderer::Style {
        text_color: theme.colors.on_surface,
    };
    let cursor = mouse::Cursor::Available(Point::new(80., 36.));
    let mut cache = Cache::default();
    let mut closed = Vec::new();
    let mut paint = Vec::new();
    let mut open = Vec::new();
    let mut open_paint = Vec::new();

    // Alternate selected labels to keep damage tracking active. Rebuild with
    // the previous tree, including dropping the old view inside the sample.
    let mut ui = UserInterface::build(
        choices(count, 1),
        viewport.logical_size(),
        cache,
        &mut renderer,
    );
    for frame in 0..WARMUP + SAMPLES {
        let start = Instant::now();
        cache = ui.into_cache();
        ui = UserInterface::build(
            choices(count, 1 + frame % 2),
            viewport.logical_size(),
            cache,
            &mut renderer,
        );
        ui.draw(&mut renderer, &theme, &style, cursor);
        let work = start.elapsed().as_secs_f64() * 1000.;
        let start = Instant::now();
        target.render(
            &mut renderer,
            &viewport,
            theme.colors.surface,
            Damage::Tracked,
        );
        if frame >= WARMUP {
            paint.push(start.elapsed().as_secs_f64() * 1000.);
            closed.push(work);
        }
    }
    drop(ui);

    for frame in 0..WARMUP + SAMPLES {
        // Establish a fresh closed control and draw its trigger outside the
        // opening measurement. Include input, layout and overlay recording.
        let mut ui = UserInterface::build(
            choices(count, 1),
            viewport.logical_size(),
            Cache::default(),
            &mut renderer,
        );
        ui.draw(&mut renderer, &theme, &style, cursor);
        target.render(
            &mut renderer,
            &viewport,
            theme.colors.surface,
            Damage::Tracked,
        );
        let start = Instant::now();
        let mut messages = Vec::new();
        for event in [
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
            Event::Window(window::Event::RedrawRequested(Instant::now())),
        ] {
            ui.update(
                &[event],
                cursor,
                &mut renderer,
                &mut iced::advanced::clipboard::Null,
                &mut messages,
            );
        }
        ui.draw(&mut renderer, &theme, &style, cursor);
        let work = start.elapsed().as_secs_f64() * 1000.;
        let start = Instant::now();
        target.render(
            &mut renderer,
            &viewport,
            theme.colors.surface,
            Damage::Tracked,
        );
        if frame >= WARMUP {
            open_paint.push(start.elapsed().as_secs_f64() * 1000.);
            open.push(work);
        }
        if frame == 0 {
            use iced::advanced::widget::{Operation, operation};
            let mut check = iced_test::Selector::find("First option");
            ui.operate(&renderer, &mut operation::black_box(&mut check));
            assert!(
                matches!(check.finish(), operation::Outcome::Some(Some(_))),
                "popup must be open"
            );
        }
    }
    println!(
        "select {} {scale}x {count} options nodes={} closed_ui={:.4}ms closed_paint={:.4}ms open_ui={:.4}ms open_paint={:.4}ms",
        if gpu.is_some() { "wgpu" } else { "tiny-skia" },
        closed_nodes(count),
        median(&mut closed),
        median(&mut paint),
        median(&mut open),
        median(&mut open_paint),
    );
}

#[test]
#[ignore = "release rendering benchmark; no wall-clock pass/fail thresholds"]
#[allow(clippy::assertions_on_constants)]
fn profile_select_rendering() {
    assert!(!cfg!(debug_assertions), "Run this benchmark with --release");
    crate::fonts::ensure_loaded();
    let backend = std::env::var("ICED_TEST_BACKEND").unwrap_or_else(|_| "tiny-skia".into());
    assert!(["tiny-skia", "wgpu"].contains(&backend.as_str()));
    #[cfg(feature = "wgpu")]
    let gpu = (backend == "wgpu").then(|| iced::futures::executor::block_on(Gpu::new()));
    #[cfg(not(feature = "wgpu"))]
    let gpu: Option<Gpu> = {
        assert_eq!(backend, "tiny-skia");
        None
    };
    for scale in [1., 2.] {
        for count in [10, 100, 1000, 5000] {
            sample(gpu.as_ref(), count, scale);
        }
    }
}

#[test]
fn closed_select_tree_is_independent_of_option_count_after_diff_and_layout() {
    let small = closed_nodes(3);
    assert_eq!(small, closed_nodes(100));
    assert_eq!(small, closed_nodes(5000));
}

#[test]
fn select_releases_the_popup_tree_after_exit_and_can_reopen_the_same_view() {
    use iced::advanced::{Layout, Shell};
    let renderer = cpu_renderer();
    let mut view = choices(5_000, 1);
    let mut tree = Tree::new(&view);
    let bounds = Size::new(320., 480.);
    let viewport = Rectangle::with_size(bounds);
    let node = view.as_widget_mut().layout(
        &mut tree,
        &renderer,
        &layout::Limits::new(Size::ZERO, bounds),
    );
    let layout = Layout::new(&node);
    let closed = nodes(&tree);
    let mut messages = Vec::new();
    let mut shell = Shell::new(&mut messages);
    let cursor = mouse::Cursor::Available(Point::new(72., 30.));
    let outside = mouse::Cursor::Available(Point::new(300., 30.));
    for _ in 0..2 {
        for event in [
            mouse::Event::ButtonPressed(mouse::Button::Left),
            mouse::Event::ButtonReleased(mouse::Button::Left),
        ] {
            view.as_widget_mut().update(
                &mut tree,
                &Event::Mouse(event),
                layout,
                cursor,
                &renderer,
                &mut iced::advanced::clipboard::Null,
                &mut shell,
                &viewport,
            );
        }
        let now = Instant::now() + Duration::from_secs(1);
        {
            let mut overlay = view
                .as_widget_mut()
                .overlay(&mut tree, layout, &renderer, &viewport, iced::Vector::ZERO)
                .expect("open");
            let popup = overlay.as_overlay_mut();
            let panel = popup.layout(&renderer, bounds);
            for event in [
                Event::Window(window::Event::RedrawRequested(now)),
                Event::Mouse(mouse::Event::WheelScrolled {
                    delta: mouse::ScrollDelta::Lines { x: 0., y: 1. },
                }),
            ] {
                crate::motion::with_time(now, || {
                    popup.update(
                        &event,
                        Layout::new(&panel),
                        outside,
                        &renderer,
                        &mut iced::advanced::clipboard::Null,
                        &mut shell,
                    )
                });
            }
        }
        let opened = nodes(&tree);
        // Eight rows fit in the 360px popup. Allow a buffer on both
        // sides plus the scrollable, without retaining the full list.
        assert!(opened > closed);
        assert!(
            opened <= closed + 4 * 12 + 4,
            "too many mounted choice nodes: {}",
            opened - closed
        );
        for delta in [0, 600] {
            let time = now + Duration::from_millis(delta);
            view.as_widget_mut().update(
                &mut tree,
                &Event::Window(window::Event::RedrawRequested(time)),
                layout,
                outside,
                &renderer,
                &mut iced::advanced::clipboard::Null,
                &mut shell,
                &viewport,
            );
            let visible = view
                .as_widget_mut()
                .overlay(&mut tree, layout, &renderer, &viewport, iced::Vector::ZERO)
                .is_some();
            assert_eq!(visible, delta == 0);
            assert_eq!(nodes(&tree), if visible { opened } else { closed });
        }
    }
    assert!(messages.is_empty());
}
