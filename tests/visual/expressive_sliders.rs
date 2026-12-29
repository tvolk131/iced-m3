//! Exercise both public sliders through iced's layout, input and drawing paths.
use super::{harness::Harness, icon, input::key, reference::Image, theme, themed_name};
use crate::{Element, Recipe, SliderSize, Theme, focus, range_slider, slider};
use iced::{
    Event, Length, Point, Size, advanced::widget::Tree, keyboard::key::Named, mouse, touch, widget,
    window,
};

const SIZES: [SliderSize; 5] = [
    SliderSize::ExtraSmall,
    SliderSize::Small,
    SliderSize::Medium,
    SliderSize::Large,
    SliderSize::ExtraLarge,
];

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Single(f32),
    Range((f32, f32)),
    Commit,
}

fn pixel(image: &Image, x: f32, y: f32) -> [u8; 4] {
    let offset = (image.width * (y * 2.) as u32 + (x * 2.) as u32) as usize * 4;
    image.pixels[offset..offset + 4].try_into().unwrap()
}

fn frame(element: impl Into<Element<'static, Msg>>) -> Image {
    Harness::new(element, Size::new(248., 176.), Theme::light()).frame()
}

fn click(ui: &mut Harness<'_, Msg>, p: (f32, f32)) {
    ui.move_to(p);
    ui.down();
    ui.up();
}

fn single(value: f32, vertical: bool) -> Element<'static, Msg> {
    focus::scope(
        slider(0.0..=100., value)
            .step(1.)
            .recipe(Recipe::Expressive)
            .vertical(vertical)
            .height(248)
            .on_change(Msg::Single)
            .on_release(Msg::Commit),
    )
}
fn range(pair: (f32, f32), vertical: bool, recipe: Recipe) -> Element<'static, Msg> {
    focus::scope(
        range_slider(0.0..=100., pair)
            .height(248)
            .vertical(vertical)
            .recipe(recipe)
            .step(1.)
            .on_change(Msg::Range)
            .on_release(Msg::Commit),
    )
}

#[test]
fn recipe_is_independent_of_motion_and_explicit_overrides_win_in_both_orders() {
    let theme = Theme::light().expressive();
    let baseline = theme.widgets();
    let modern = theme.widgets().recipe(Recipe::Expressive);
    let ordinary = frame(slider(0.0..=10., 5.).on_change(Msg::Single));
    let xs = frame(
        slider(0.0..=10., 5.)
            .size(SliderSize::ExtraSmall)
            .on_change(Msg::Single),
    );
    assert!(ordinary != xs);
    assert!(frame(baseline.slider(0.0..=10., 5.).on_change(Msg::Single)) == ordinary);
    assert!(frame(modern.slider(0.0..=10., 5.).on_change(Msg::Single)) == xs);
    let configured = || modern.slider(0.0..=10., 5.).on_change(Msg::Single);
    assert!(
        frame(
            configured()
                .recipe(Recipe::Baseline)
                .size(SliderSize::Large)
                .inset_icon(icon::add())
        ) == ordinary
    );
    assert!(
        frame(
            configured()
                .vertical(true)
                .centered(true)
                .recipe(Recipe::Baseline)
        ) == ordinary
    );
    let pair = || range_slider(0.0..=10., (2., 8.)).on_change(Msg::Range);
    assert!(
        frame(pair())
            == frame(
                modern
                    .range_slider(0.0..=10., (2., 8.))
                    .on_change(Msg::Range)
                    .recipe(Recipe::Baseline)
            )
    );
    assert!(
        frame(pair().size(SliderSize::Medium))
            == frame(pair().size(SliderSize::Medium).recipe(Recipe::Expressive))
    );
    assert!(
        frame(pair().recipe(Recipe::Expressive))
            == frame(
                modern
                    .range_slider(0.0..=10., (2., 8.))
                    .on_change(Msg::Range)
            )
    );
}

#[test]
fn unlabeled_sliders_have_no_hidden_text_children() {
    let count = |e: Element<'static, Msg>| Tree::new(&e).children.len();
    for recipe in [Recipe::Baseline, Recipe::Expressive] {
        let one = || slider(0.0..=1., 0.3).recipe(recipe);
        let two = || range_slider(0.0..=1., (0.2, 0.5)).recipe(recipe);
        assert_eq!(count(one().into()), 0);
        assert_eq!(count(two().into()), 0);
        assert_eq!(count(one().labeled(true).into()), 1);
        assert_eq!(count(two().labeled(true).into()), 2);
        assert_eq!(
            count(two().value_labels("Low", "High").labeled(false).into()),
            0
        );
    }
    assert_eq!(
        count(slider(0.0..=1., 0.5).inset_icon(icon::add()).into()),
        1
    );
    assert_eq!(
        count(
            slider(0.0..=1., 0.5)
                .inset_icon(icon::add())
                .size(SliderSize::Small)
                .into()
        ),
        0
    );
}

fn focused_slider(element: impl Into<Element<'static, Msg>>, tabs: usize) -> Image {
    let mut ui = Harness::new(focus::scope(element), Size::new(360., 140.), Theme::light());
    for _ in 0..tabs {
        ui.tap_key(key(Named::Tab));
    }
    ui.at(5);
    ui.frame();
    ui.at(900);
    ui.frame()
}

#[test]
fn slider_labels_distinguish_fine_stops_and_preserve_custom_text() {
    for recipe in [Recipe::Baseline, Recipe::Expressive] {
        let render = |value, label: Option<&str>| {
            let control = slider(0.0..=1., value)
                .step(0.001)
                .recipe(recipe)
                .labeled(true)
                .on_change(Msg::Single);
            focused_slider(
                match label {
                    Some(text) => control.value_label(text),
                    None => control,
                },
                1,
            )
        };
        for (value, expected) in [(0.5, "0.5"), (0.501, "0.501"), (0.502, "0.502")] {
            let auto = render(value, None);
            assert!(
                auto == render(value, Some(expected)),
                "{recipe:?} {expected}"
            );
            assert!(auto != render(value, Some("50%")));
        }
    }
}

#[test]
fn range_slider_labels_keep_the_fractional_origin_and_short_last_interval() {
    for recipe in [Recipe::Baseline, Recipe::Expressive] {
        for tabs in [1, 2] {
            let render = |labels: Option<(&str, &str)>| {
                let control = range_slider(0.0005..=0.00251, (0.0025, 0.00251))
                    .step(0.001)
                    .recipe(recipe)
                    .labeled(true)
                    .on_change(Msg::Range);
                focused_slider(
                    match labels {
                        Some((lower, upper)) => control.value_labels(lower, upper),
                        None => control,
                    },
                    tabs,
                )
            };
            let auto = render(None);
            assert!(
                auto == render(Some(("0.0025", "0.00251"))),
                "{recipe:?} handle {tabs}"
            );
            assert!(auto != render(Some(("Low", "High"))));
        }
    }
}

#[test]
fn all_sizes_match_the_track_handle_gap_and_stop_measurements() {
    for ((size, track), handle) in SIZES
        .into_iter()
        .zip([16., 24., 40., 56., 96.])
        .zip([44., 44., 52., 68., 108.])
    {
        assert_eq!((size.track_height(), size.handle_height()), (track, handle));
        let img = frame(slider(0.0..=100., 50.).size(size).on_change(Msg::Single));
        let y = (handle + 20.) / 2.;
        let bg = pixel(&img, 1., 1.);
        let active = pixel(&img, 70., y);
        let inactive = pixel(&img, 170., y);
        assert_ne!(active, inactive);
        assert_ne!(inactive, bg);
        for (x, color) in [(70., active), (170., inactive)] {
            assert_eq!(pixel(&img, x, y - track / 2.), color);
            assert_eq!(pixel(&img, x, y + track / 2.), bg);
        }
        // Tiny Skia antialiases the rounded tip at the first covered row.
        assert_eq!(pixel(&img, 124., 9.5), bg);
        assert_ne!(pixel(&img, 124., 10.), bg);
        assert_eq!(pixel(&img, 124., 11.), active);
        assert_ne!(pixel(&img, 124., 9.5 + handle), bg);
        assert_eq!(pixel(&img, 124., 10. + handle), bg);
        assert_eq!(pixel(&img, 115., y), active);
        assert_eq!(pixel(&img, 116., y), bg);
        assert_eq!(pixel(&img, 121., y), bg);
        assert_eq!(pixel(&img, 122., y), active);
        assert_eq!(pixel(&img, 125., y), active);
        assert_eq!(pixel(&img, 126., y), bg);
        assert_eq!(pixel(&img, 131., y), bg);
        assert_eq!(pixel(&img, 132., y), inactive);
        assert_ne!(pixel(&img, 218., y), inactive);
        assert_eq!(pixel(&img, 220., y), inactive);
    }
}

#[test]
fn center_gap_inactive_endpoints_and_step_colors_follow_the_active_side() {
    let view = |v| frame(slider(-50.0..=50., v).centered(true).on_change(Msg::Single));
    let negative = view(-25.);
    let positive = view(25.);
    let bg = pixel(&positive, 0., 0.);
    let active = pixel(&positive, 145., 32.);
    let inactive = pixel(&positive, 90., 32.);
    assert_ne!(active, inactive);
    assert_eq!(pixel(&negative, 90., 32.), active);
    assert_eq!(pixel(&negative, 145., 32.), inactive);
    for img in [&negative, &positive] {
        assert_eq!(pixel(img, 124., 32.), bg);
        assert_ne!(pixel(img, 30., 32.), inactive);
        assert_ne!(pixel(img, 218., 32.), inactive);
    }
    let ticks = frame(
        slider(0.0..=100., 50.)
            .recipe(Recipe::Expressive)
            .step(10.)
            .ticks(true)
            .on_change(Msg::Single),
    );
    assert_ne!(pixel(&ticks, 64., 32.), active);
    assert_ne!(pixel(&ticks, 184., 32.), inactive);
    assert_eq!(pixel(&ticks, 124., 32.), active);
    let dense = frame(
        slider(0.0..=100., 50.)
            .recipe(Recipe::Expressive)
            .step(0.001)
            .ticks(true)
            .on_change(Msg::Single),
    );
    assert!(dense == frame(single(50., false)));
}

#[test]
fn inset_icon_moves_to_the_inactive_side_and_never_clips_the_handle() {
    let render = |v, size, centered, icon_enabled| {
        let s = slider(0.0..=100., v)
            .size(size)
            .centered(centered)
            .on_change(Msg::Single);
        frame(if icon_enabled {
            s.inset_icon(icon::add())
        } else {
            s
        })
    };
    for size in SIZES {
        for value in [0., 50.] {
            let plain = render(value, size, false, false);
            let img = render(value, size, false, true);
            if let Some(icon) = size.icon_size() {
                let y = (size.handle_height() + 20.) / 2.;
                let x = if value == 0. {
                    40.
                } else if icon == 24. {
                    29.
                } else {
                    32.
                };
                assert_ne!(
                    pixel(&plain, x + icon / 2., y),
                    pixel(&img, x + icon / 2., y)
                );
                assert!(plain.crop(212, 0, 284, 352) == img.crop(212, 0, 284, 352));
            } else {
                assert!(plain == img);
            }
            assert!(render(value, size, true, true) == render(value, size, true, false));
        }
    }
}

#[test]
fn rotated_single_and_range_use_the_painted_axis_and_commit_once() {
    for vertical in [false, true] {
        let size = if vertical {
            Size::new(64., 248.)
        } else {
            Size::new(248., 64.)
        };
        let at = |v: f32| {
            if vertical {
                (32., 224. - 2. * v)
            } else {
                (24. + 2. * v, 32.)
            }
        };
        let mut ui = Harness::new(single(50., vertical), size, Theme::light());
        ui.move_to(at(25.));
        ui.down();
        ui.rebuild(single(25., vertical));
        ui.move_to(at(80.));
        ui.move_to(at(130.));
        ui.up();
        assert_eq!(
            ui.messages,
            [
                Msg::Single(25.),
                Msg::Single(80.),
                Msg::Single(100.),
                Msg::Commit
            ]
        );
        ui.messages.clear();
        ui.rebuild(range((20., 80.), vertical, Recipe::Expressive));
        ui.move_to(at(20.));
        ui.down();
        ui.move_to(at(90.));
        ui.up();
        assert_eq!(ui.messages, [Msg::Range((80., 80.)), Msg::Commit]);
        ui.messages.clear();
        ui.rebuild(range((20., 80.), vertical, Recipe::Expressive));
        click(&mut ui, at(100.));
        assert_eq!(ui.messages, [Msg::Range((20., 100.)), Msg::Commit]);
    }
}

#[test]
fn separating_coincident_handles_gives_the_moved_handle_keyboard_focus() {
    for (recipe, vertical) in [
        (Recipe::Baseline, false),
        (Recipe::Expressive, false),
        (Recipe::Expressive, true),
    ] {
        let size = if vertical {
            Size::new(64., 248.)
        } else {
            Size::new(248., 64.)
        };
        for end in [25., 75.] {
            let at = |v: f32| {
                if vertical {
                    (32., 224. - 2. * v)
                } else {
                    (24. + 2. * v, 24.)
                }
            };
            let mut ui = Harness::new(range((50., 50.), vertical, recipe), size, Theme::light());
            ui.move_to(at(50.));
            ui.down();
            ui.move_to(at(end));
            ui.up();
            let pair = if end == 25. { (25., 50.) } else { (50., 75.) };
            assert_eq!(ui.messages, [Msg::Range(pair), Msg::Commit]);
            ui.rebuild(range(pair, vertical, recipe));
            ui.tap_key(key(Named::ArrowUp));
            let next = if end == 25. { (26., 50.) } else { (50., 76.) };
            assert_eq!(&ui.messages[2..], [Msg::Range(next), Msg::Commit]);
        }
    }
}

#[test]
fn moving_one_end_of_a_wide_range_preserves_the_other_value_exactly() {
    for recipe in [Recipe::Baseline, Recipe::Expressive] {
        let mut ui = Harness::new(
            focus::scope(
                range_slider(-1.0e9..=1.0e9, (-10., 1.))
                    .recipe(recipe)
                    .on_change(Msg::Range),
            ),
            Size::new(248., 64.),
            Theme::light(),
        );
        ui.tap_key(key(Named::Tab));
        ui.tap_key(key(Named::Home));
        click(&mut ui, (224., 24.));
        assert_eq!(
            ui.messages,
            [Msg::Range((-1.0e9, 1.)), Msg::Range((-10., 1.0e9))]
        );
    }
}

#[test]
fn paging_brackets_partial_stops_and_pointer_selects_the_closest_endpoint() {
    for recipe in [Recipe::Baseline, Recipe::Expressive] {
        let view = |v| {
            focus::scope(
                slider(0.0..=31., v)
                    .recipe(recipe)
                    .step(3.)
                    .on_change(Msg::Single)
                    .on_release(Msg::Commit),
            )
        };
        let mut ui = Harness::new(view(31.), Size::new(358., 64.), Theme::light());
        ui.tap_key(key(Named::Tab));
        ui.event(key(Named::Space).press());
        ui.tap_key(key(Named::ArrowLeft));
        ui.event(key(Named::Space).release());
        assert_eq!(ui.messages, [Msg::Single(3.), Msg::Commit]);
        ui.rebuild(view(30.));
        click(&mut ui, (331., 24.));
        assert_eq!(&ui.messages[2..], [Msg::Single(31.), Msg::Commit]);
    }
}

#[test]
fn touch_ownership_axis_changes_and_loss_of_window_focus_cancel_cleanly() {
    let mut ui = Harness::new(single(50., false), Size::new(248., 248.), Theme::light());
    let position = Point::new(124., 32.);
    let id = touch::Finger(1);
    ui.move_to(position);
    ui.event(Event::Touch(touch::Event::FingerPressed { id, position }));
    ui.event(Event::Touch(touch::Event::FingerLifted {
        id: touch::Finger(2),
        position,
    }));
    ui.event(Event::Touch(touch::Event::FingerLost { id, position }));
    ui.event(Event::Touch(touch::Event::FingerLifted { id, position }));
    assert!(ui.messages.is_empty());
    ui.event(Event::Touch(touch::Event::FingerPressed { id, position }));
    ui.move_to((144., 32.));
    ui.event(Event::Touch(touch::Event::FingerMoved {
        id,
        position: Point::new(144., 32.),
    }));
    ui.event(Event::Touch(touch::Event::FingerLifted {
        id,
        position: Point::new(144., 32.),
    }));
    assert_eq!(ui.messages, [Msg::Single(60.), Msg::Commit]);
    ui.messages.clear();
    ui.move_to(position);
    ui.down();
    ui.rebuild(single(50., true));
    ui.up();
    ui.tap_key(key(Named::Tab));
    ui.event(key(Named::ArrowUp).press());
    ui.event(Event::Window(window::Event::Unfocused));
    ui.event(Event::Window(window::Event::Focused));
    ui.event(key(Named::ArrowUp).release());
    assert_eq!(ui.messages, [Msg::Single(51.)]);
}

#[test]
fn vertical_labels_are_outside_the_pointer_target_and_follow_scaled_text() {
    let mut theme = Theme::light().reduced_motion(true);
    theme.typography = theme.typography.scaled(2.);
    let mut ui = Harness::new(
        focus::scope(
            theme
                .widgets()
                .slider(0.0..=100., 50.)
                .vertical(true)
                .height(248)
                .width(192)
                .value_label("50%")
                .on_change(Msg::Single),
        ),
        Size::new(200., 248.),
        theme,
    );
    ui.at(0);
    ui.frame();
    click(&mut ui, (96., 95.));
    assert!(ui.messages.is_empty());
    ui.tap_key(key(Named::Tab));
    ui.at(50);
    let frame = ui.frame();
    let bg = pixel(&frame, 0., 0.);
    assert_ne!(pixel(&frame, 100., 93.), bg);
    assert_eq!(pixel(&frame, 100., 91.), bg);
    click(&mut ui, (32., 74.));
    assert_eq!(ui.messages, [Msg::Single(75.)]);
}

#[test]
fn expressive_label_and_grip_retarget_and_settle_without_changing_hit_geometry() {
    for reduced in [false, true] {
        let mut ui = Harness::new(
            focus::scope(
                slider(0.0..=100., 50.)
                    .recipe(Recipe::Expressive)
                    .labeled(true)
                    .on_change(Msg::Single),
            ),
            Size::new(248., 112.),
            Theme::light().expressive().reduced_motion(reduced),
        );
        ui.at(0);
        let idle = ui.frame();
        ui.move_to((124., 80.));
        ui.at(100);
        assert!(idle == ui.frame(), "hover only changes the cursor");
        ui.down();
        ui.at(140);
        let partial = ui.frame();
        assert!(partial != idle);
        ui.up();
        ui.at(165);
        ui.down();
        ui.at(1165);
        let pressed = ui.frame();
        assert_eq!(partial == pressed, reduced);
        let bg = pixel(&idle, 0., 0.);
        assert_eq!(pixel(&pressed, 122., 80.), bg);
        assert_eq!(pixel(&pressed, 123., 80.), pixel(&idle, 124., 80.));
        assert_eq!(pixel(&pressed, 116., 80.), pixel(&idle, 80., 80.));
        assert_ne!(pixel(&pressed, 124., 20.), bg);
        ui.up();
        ui.at(2165);
        assert_eq!(ui.at(2200), window::RedrawRequest::Wait);
        assert!(ui.frame() == idle);
        assert!(ui.messages.is_empty());
    }
}

fn labeled_range() -> Element<'static, Msg> {
    focus::scope(
        range_slider(0.0..=100., (20., 80.))
            .recipe(Recipe::Expressive)
            .step(10.)
            .ticks(true)
            .value_labels("20%", "80%")
            .on_change(Msg::Range),
    )
}

#[test]
fn focus_moves_the_single_indicator_between_handles() {
    let mut ui = Harness::new(labeled_range(), Size::new(248., 112.), Theme::light());
    ui.at(0);
    let idle = ui.frame();
    let bg = pixel(&idle, 0., 0.);
    for (i, (selected, other)) in [(64., 184.), (184., 64.), (64., 184.)]
        .into_iter()
        .enumerate()
    {
        let start = 500 * i as u64;
        ui.tap_key(key(Named::Tab));
        ui.at(start);
        ui.at(start + 40);
        assert_eq!(pixel(&ui.frame(), other, 10.), bg);
        ui.at(start + 450);
        let settled = ui.frame();
        assert_ne!(pixel(&settled, selected, 10.), bg);
        assert_eq!(pixel(&settled, other, 10.), bg);
    }
}

#[test]
fn vertical_input_respects_the_scroll_offset_and_leaves_the_wheel_to_the_parent() {
    let mut ui = Harness::new(
        widget::scrollable(single(50., true)).width(96).height(148),
        Size::new(120., 248.),
        Theme::light(),
    );
    click(&mut ui, (32., 174.));
    assert!(ui.messages.is_empty());
    ui.move_to((32., 74.));
    ui.event(Event::Mouse(mouse::Event::WheelScrolled {
        delta: mouse::ScrollDelta::Lines { x: 0., y: -100. },
    }));
    ui.at(100);
    // The last 148px are visible now. Local y=174 is 25% up the track.
    click(&mut ui, (32., 74.));
    assert_eq!(ui.messages, [Msg::Single(25.), Msg::Commit]);
}

#[test]
fn constrained_tracks_and_changing_label_and_icon_slots_keep_focus() {
    let build = |label, icon| {
        let s = slider(0.0..=10., 5.)
            .size(SliderSize::Medium)
            .step(1.)
            .labeled(label)
            .on_change(Msg::Single);
        focus::scope(if icon { s.inset_icon(icon::add()) } else { s })
    };
    let mut ui = Harness::new(build(false, false), Size::new(32., 36.), Theme::light());
    click(&mut ui, (26., 20.));
    assert!(ui.messages.is_empty());
    ui.tap_key(key(Named::Tab));
    for (label, icon) in [(false, true), (true, true), (true, false), (false, false)] {
        ui.rebuild(build(label, icon));
        ui.at(100);
        ui.frame();
        ui.tap_key(key(Named::ArrowRight));
        assert_eq!(ui.messages.pop(), Some(Msg::Single(6.)));
    }
    ui.resize(Size::new(248., 120.));
    ui.rebuild(build(true, true));
    ui.at(750);
    ui.frame();
    click(&mut ui, (204., 84.));
    assert_eq!(ui.messages, [Msg::Single(9.)]);
}

#[test]
#[ignore = "reference suite; run with --ignored"]
fn visual_references_expressive_sliders() {
    for dark in [false, true] {
        let case = themed_name("expressive-sliders", dark);
        let mut sizes = widget::Column::new();
        for (size, value) in SIZES.into_iter().zip([60., 40., 0., 45., 80.]) {
            let s = slider(0.0..=100., value).size(size).on_change(Msg::Single);
            sizes = sizes.push(if size.icon_size().is_some() {
                s.inset_icon(icon::add())
            } else {
                s
            });
        }
        let mut ui = Harness::new(sizes, Size::new(340., 416.), theme(dark));
        ui.capture_at(0, &format!("{case}/sizes"));
        let pair = |values| {
            range_slider(0.0..=100., values)
                .size(SliderSize::Small)
                .step(10.)
                .ticks(true)
                .on_change(Msg::Range)
        };
        let centered = |value| {
            slider(-50.0..=50., value)
                .centered(true)
                .on_change(Msg::Single)
        };
        let variants = widget::column![
            centered(-30.),
            centered(0.),
            centered(35.).step(5.).ticks(true),
            pair((0., 100.)),
            pair((50., 50.)),
            pair((20., 80.)).disabled(true),
            slider(0.0..=1., 1.)
                .inset_icon(icon::add())
                .on_change(Msg::Single),
        ];
        let mut ui = Harness::new(variants, Size::new(340., 456.), theme(dark));
        ui.capture_at(0, &format!("{case}/tracks"));

        let vertical = focus::scope(widget::row![
            slider(0.0..=100., 40.)
                .vertical(true)
                .height(Length::Fill)
                .value_label("40%")
                .on_change(Msg::Single),
            centered(-25.).vertical(true).height(Length::Fill),
            pair((30., 80.)).vertical(true).height(Length::Fill),
            slider(0.0..=1., 0.6)
                .inset_icon(icon::add())
                .vertical(true)
                .height(Length::Fill)
                .on_change(Msg::Single),
        ]);
        let mut ui = Harness::new(vertical, Size::new(336., 284.), theme(dark));
        ui.at(0);
        ui.frame();
        ui.tap_key(key(Named::Tab));
        ui.capture_at(500, &format!("{case}/vertical"));

        let mut ui = Harness::new(labeled_range(), Size::new(248., 112.), theme(dark));
        ui.at(0);
        ui.frame();
        ui.tap_key(key(Named::Tab));
        ui.capture_at(500, &format!("{case}/lower"));
        ui.tap_key(key(Named::Tab));
        ui.capture_at(1000, &format!("{case}/upper"));
        ui.move_to((184., 80.));
        ui.down();
        ui.capture_at(1500, &format!("{case}/held"));
        ui.up();
        ui.capture_at(1550, &format!("{case}/releasing"));
        ui.capture_at(2000, &format!("{case}/released"));

        let mut theme = theme(dark).expressive();
        theme.typography = theme.typography.scaled(2.);
        let s = theme
            .widgets()
            .slider(0.0..=100., 100.)
            .size(SliderSize::Medium)
            .value_label("100%")
            .on_change(Msg::Single);
        let mut ui = Harness::new(focus::scope(s), Size::new(284., 140.), theme);
        ui.at(0);
        ui.frame();
        ui.move_to((260., 104.));
        ui.down();
        ui.capture_at(40, &format!("{case}/pressing-scaled"));
        ui.capture_at(700, &format!("{case}/held-scaled"));
    }
}
