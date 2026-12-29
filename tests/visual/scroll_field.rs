//! Wheel and time picker contracts exercised through iced's UI runtime.
use super::{harness::Harness, input::key, theme, themed_name};
use crate::{
    Element, Recipe, ScrollFieldSize, Theme, Time, TimePart, button, focus, scroll_field,
    scroll_time_picker, time_picker,
};
use iced::{
    Event, Point, Size,
    keyboard::{self, key::Named},
    mouse, touch, widget, window,
};

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Pick(i32),
    Text(&'static str),
    Other,
    Time(Time),
    Confirm(Time),
    Part(TimePart),
    Toggle,
    Hour(String),
    Minute(String),
    Period(bool),
    Cancel,
}
fn ui(view: impl Into<Element<'static, Msg>>) -> Harness<'static, Msg> {
    let mut h = Harness::new(
        focus::scope(view),
        Size::new(360., 360.),
        Theme::light().reduced_motion(true),
    );
    h.at(0);
    h.frame();
    h
}
fn field(selected: i32, looping: bool) -> Element<'static, Msg> {
    scroll_field(0..=9, selected)
        .format(|v| format!("{v:02}"))
        .looping(looping)
        .on_change(Msg::Pick)
        .into()
}
fn press(h: &mut Harness<'_, Msg>, k: Named) {
    h.tap_key(key(k));
}
fn type_text(h: &mut Harness<'_, Msg>, text: &str) {
    for ch in text.chars() {
        let s = ch.to_string();
        h.tap_key(key(keyboard::Key::Character(s.clone().into())).text(&s));
    }
}
fn wheel(h: &mut Harness<'_, Msg>, delta: mouse::ScrollDelta) {
    h.event(Event::Mouse(mouse::Event::WheelScrolled { delta }));
}
fn lines(h: &mut Harness<'_, Msg>, y: f32) {
    wheel(h, mouse::ScrollDelta::Lines { x: 0., y });
}
fn tap(h: &mut Harness<'_, Msg>, x: f32, y: f32) {
    h.move_to((x, y));
    h.down();
    h.up();
}

#[test]
fn minimum_widths_and_extended_neighbor_targets_have_distinct_edges() {
    for size in [
        ScrollFieldSize::Small,
        ScrollFieldSize::Medium,
        ScrollFieldSize::Large,
    ] {
        let mut h = ui(scroll_field(0..=9, 5).size(size).on_change(Msg::Pick));
        let b = h.find("5");
        assert_eq!(b.width, size.min_width());
        assert_eq!(b.center_y(), 72.);
        for y in [0., 47., 96., 143., 145.] {
            tap(&mut h, b.center_x(), y);
        }
        tap(&mut h, b.width + 1., 18.);
        assert_eq!(
            h.messages,
            [Msg::Pick(4), Msg::Pick(4), Msg::Pick(6), Msg::Pick(6)]
        );
    }
}
#[test]
fn arrows_home_end_and_wheel_respect_finite_and_looping_endpoints() {
    for looping in [true, false] {
        let mut h = ui(field(0, looping));
        press(&mut h, Named::Tab);
        press(&mut h, Named::ArrowUp);
        h.move_to((30., 20.));
        lines(&mut h, 1.);
        tap(&mut h, 26., 18.);
        if looping {
            assert_eq!(h.messages, [Msg::Pick(9), Msg::Pick(9), Msg::Pick(9)]);
        } else {
            assert!(h.messages.is_empty());
        }
        h.messages.clear();
        press(&mut h, Named::End);
        h.rebuild(focus::scope(field(9, looping)));
        h.at(1);
        press(&mut h, Named::Home);
        press(&mut h, Named::ArrowDown);
        let mut expected = vec![Msg::Pick(9), Msg::Pick(0)];
        if looping {
            expected.push(Msg::Pick(0));
        }
        assert_eq!(h.messages, expected);
    }
}
#[test]
fn fractional_wheel_steps_accumulate_and_reversal_clears_the_residue() {
    let mut h = ui(field(5, false));
    h.move_to((45., 40.));
    for y in [-27., -26.] {
        wheel(&mut h, mouse::ScrollDelta::Pixels { x: 0., y });
    }
    assert!(h.messages.is_empty());
    wheel(&mut h, mouse::ScrollDelta::Pixels { x: 0., y: -1. });
    lines(&mut h, -0.8);
    lines(&mut h, 1.);
    lines(&mut h, -40.);
    lines(&mut h, f32::NAN);
    h.leave();
    lines(&mut h, 1.);
    assert_eq!(h.messages, [Msg::Pick(6), Msg::Pick(4), Msg::Pick(9)]);
}
#[test]
fn drag_previews_rows_and_commits_once_at_nearest_on_release() {
    for (distance, expected) in [
        (26., None),
        (28., Some(6)),
        (-100., Some(3)),
        (480., Some(9)),
    ] {
        let mut h = ui(field(5, false));
        h.move_to((45., 72.));
        h.down();
        let initial = h.frame();
        h.move_to((45., 72. - distance));
        assert!(h.messages.is_empty());
        assert!(initial != h.frame());
        h.up();
        assert_eq!(h.messages, expected.map(Msg::Pick).as_slice());
    }
}
#[test]
fn touch_cancellation_and_second_fingers_do_not_commit_a_drag() {
    use touch::Event::*;
    let mut h = ui(field(5, true));
    let id = touch::Finger(2);
    let position = Point::new(52., 84.);
    h.move_to(position);
    h.event(Event::Touch(FingerPressed { id, position }));
    let top = Point::new(52., 23.);
    h.move_to(top);
    h.event(Event::Touch(FingerMoved { id, position: top }));
    h.event(Event::Touch(FingerLifted {
        id: touch::Finger(1),
        position: top,
    }));
    h.event(Event::Touch(FingerLost { id, position: top }));
    h.move_to(top);
    h.event(Event::Touch(FingerLifted { id, position: top }));
    assert!(h.messages.is_empty());
    h.move_to(position);
    h.event(Event::Touch(FingerPressed { id, position }));
    h.move_to(top);
    h.event(Event::Touch(FingerLifted { id, position: top }));
    assert_eq!(h.messages, [Msg::Pick(6)]);
}
#[test]
fn blur_and_disabling_cancel_pending_input() {
    for disable in [false, true] {
        let mut h = ui(field(5, false));
        h.move_to((40., 100.));
        h.down();
        h.move_to((40., 44.));
        if disable {
            h.rebuild(focus::scope(
                scroll_field(0..=9, 5).on_change(Msg::Pick).disabled(true),
            ));
        } else {
            h.event(Event::Window(window::Event::Unfocused));
        }
        h.up();
        assert!(h.messages.is_empty());
    }
}
#[test]
fn direct_entry_accepts_padded_or_unpadded_values_and_rejects_unknowns() {
    for text in ["7", "07"] {
        let mut h = ui(field(5, false));
        press(&mut h, Named::Tab);
        press(&mut h, Named::Enter);
        type_text(&mut h, "12");
        press(&mut h, Named::Enter);
        assert!(h.messages.is_empty());
        h.find("Invalid value");
        press(&mut h, Named::Escape);
        type_text(&mut h, text);
        press(&mut h, Named::Enter);
        assert_eq!(h.messages, [Msg::Pick(7)]);
    }
}
#[test]
fn text_autocompletes_and_tab_discards_uncommitted_input() {
    let mut h = ui(widget::column![
        scroll_field(["May", "June", "July"], "May").on_change(Msg::Text),
        button("Next").on_press(Msg::Other)
    ]);
    press(&mut h, Named::Tab);
    type_text(&mut h, "jul");
    press(&mut h, Named::Enter);
    press(&mut h, Named::Space);
    type_text(&mut h, "ju");
    press(&mut h, Named::Tab);
    h.at(15);
    press(&mut h, Named::Enter);
    assert_eq!(h.messages, [Msg::Text("July"), Msg::Other]);
}
#[test]
fn inert_options_skip_tab_and_never_invoke_the_callback() {
    let mut h = ui(widget::row![
        scroll_field([], 1).on_change(Msg::Pick),
        scroll_field(1..4, 7).on_change(Msg::Pick),
        scroll_field(1..4, 1).disabled(true).on_change(Msg::Pick),
        button("Go").padding(0).on_press(Msg::Other)
    ]);
    press(&mut h, Named::Tab);
    press(&mut h, Named::Enter);
    for x in [20., 120., 220.] {
        tap(&mut h, x, 130.);
        lines(&mut h, -1.);
    }
    assert_eq!(h.messages, [Msg::Other]);
}

#[test]
fn animated_wrap_and_reversal_keep_position_and_stop_requesting_frames() {
    for (t, reduced) in [
        (Theme::light(), false),
        (Theme::light().expressive(), false),
        (Theme::light().expressive().reduced_motion(true), true),
    ] {
        let mut h = Harness::new(field(9, true), Size::new(110., 150.), t);
        h.at(0);
        let initial = h.frame();
        h.rebuild(field(0, true));
        h.at(1);
        assert_eq!(initial != h.frame(), reduced);
        h.at(44);
        let middle = h.frame();
        assert!(initial != middle);
        h.rebuild(field(9, true));
        h.at(44);
        assert_eq!(middle != h.frame(), reduced);
        h.at(1300);
        assert!(initial == h.frame());
        assert_eq!(h.at(1500), window::RedrawRequest::Wait);
    }
}

#[test]
fn finite_edges_pass_wheel_to_parent_and_scrolled_fields_use_translated_coordinates() {
    let mut h = ui(widget::scrollable(widget::column![
        field(9, false),
        field(5, true),
        widget::space().height(600),
    ])
    .height(240));
    h.move_to((35., 100.));
    lines(&mut h, -1.);
    h.at(200);
    let center = h.find("05").center();
    assert!(center.y < 216.);
    // End iced’s parent scroll transaction before beginning a fresh gesture.
    h.leave();
    h.move_to(center);
    lines(&mut h, -1.);
    h.at(400);
    assert_eq!(h.find("05").center(), center);
    h.move_to((center.x, center.y - 44.));
    let id = touch::Finger(0);
    let position = Point::new(center.x, center.y - 44.);
    h.event(Event::Touch(touch::Event::FingerPressed { id, position }));
    h.event(Event::Touch(touch::Event::FingerLifted { id, position }));
    assert_eq!(h.messages, [Msg::Pick(6), Msg::Pick(4)]);
}

fn time(hour: u8, minute: u8) -> Time {
    Time::new(hour, minute).unwrap()
}

#[test]
fn wheel_time_wraps_independently_and_preserves_the_period() {
    for (hour, format24, next, prev) in [
        (0, false, 1, 11),
        (12, false, 13, 23),
        (23, false, 12, 22),
        (0, true, 1, 23),
        (23, true, 0, 22),
    ] {
        let mut h = ui(scroll_time_picker(time(hour, 59))
            .format24(format24)
            .on_change(Msg::Time));
        press(&mut h, Named::Tab);
        press(&mut h, Named::ArrowDown);
        press(&mut h, Named::ArrowUp);
        press(&mut h, Named::Tab);
        press(&mut h, Named::ArrowDown);
        type_text(&mut h, "7");
        press(&mut h, Named::Enter);
        assert_eq!(
            h.messages,
            [
                Msg::Time(time(next, 59)),
                Msg::Time(time(prev, 59)),
                Msg::Time(time(hour, 0)),
                Msg::Time(time(hour, 7))
            ]
        );
    }
}

#[test]
fn period_buttons_share_a_tab_stop_and_keyboard_switch_works_at_both_edges() {
    for (hour, key, result) in [(0, Named::ArrowDown, 12), (12, Named::ArrowUp, 0)] {
        let mut h = ui(scroll_time_picker(time(hour, 30))
            .on_change(Msg::Time)
            .on_toggle_input(Msg::Toggle));
        for _ in 0..3 {
            press(&mut h, Named::Tab);
        }
        press(&mut h, key);
        press(&mut h, Named::Enter);
        press(&mut h, Named::Tab);
        press(&mut h, Named::Enter);
        let pm = h.find("PM").center();
        for x in [-23., 23.] {
            tap(&mut h, pm.x + x, pm.y + 48.);
        }
        assert_eq!(
            h.messages,
            [
                Msg::Time(time(result, 30)),
                Msg::Toggle,
                Msg::Toggle,
                Msg::Toggle
            ]
        );
    }
}

#[test]
fn callbacks_are_deferred_and_confirmation_reports_the_controlled_time() {
    let calls = std::rc::Rc::new(std::cell::Cell::new(0));
    let count = calls.clone();
    let mut h = ui(scroll_time_picker(time(0, 15))
        .on_change(move |t| {
            count.set(count.get() + 1);
            Msg::Time(t)
        })
        .on_cancel(Msg::Cancel)
        .on_confirm(Msg::Confirm));
    assert_eq!(calls.get(), 0);
    h.click("PM");
    h.click("OK");
    h.click("Cancel");
    assert_eq!(calls.get(), 1);
    assert_eq!(
        h.messages,
        [
            Msg::Time(time(12, 15)),
            Msg::Confirm(time(0, 15)),
            Msg::Cancel
        ]
    );
}

fn numeric(hour: &str, minute: &str, format24: bool) -> crate::TimePicker<'static, Msg> {
    scroll_time_picker(time(8, 30))
        .input_mode(true)
        .format24(format24)
        .on_toggle_input(Msg::Toggle)
        .hour_input(hour, Msg::Hour)
        .minute_input(minute, Msg::Minute)
        .input_period(true, Msg::Period)
        .on_change(Msg::Time)
}

#[test]
fn numeric_entry_validates_both_parts_before_ok_or_enter() {
    for (hour, minute, format24, expected) in [
        ("00", "30", false, None),
        ("12", "60", false, None),
        ("24", "00", true, None),
        ("1", "x", true, None),
        ("12", "5", false, Some(time(12, 5))),
        ("00", "00", true, Some(time(0, 0))),
    ] {
        let mut h = ui(numeric(hour, minute, format24)
            .on_confirm(Msg::Confirm)
            .on_cancel(Msg::Cancel));
        press(&mut h, Named::Tab);
        press(&mut h, Named::Enter);
        h.click("OK");
        let expected = expected
            .map(|t| vec![Msg::Confirm(t), Msg::Confirm(t)])
            .unwrap_or_default();
        assert_eq!(h.messages, expected);
        h.click("Cancel");
        assert_eq!(h.messages.last(), Some(&Msg::Cancel));
    }
    let mut h = ui(numeric("1", "02", false));
    h.click("AM");
    h.click("Apply");
    assert_eq!(h.messages, [Msg::Period(false), Msg::Time(time(13, 2))]);
}

#[test]
fn expressive_dial_rings_match_pointer_and_clockwise_keys_in_both_orientations() {
    for horizontal in [false, true] {
        let mut h = ui(Theme::light()
            .widgets()
            .recipe(Recipe::Expressive)
            .time_picker(time(9, 25), TimePart::Hour)
            .horizontal(horizontal)
            .format24(true)
            .on_part(Msg::Part)
            .on_change(Msg::Time));
        h.resize(Size::new(600., 520.));
        let outer = h.find("00").center();
        let inner = h.find("12").center();
        assert!(outer.y < inner.y);
        assert_eq!(outer.x > h.find("25").center_x(), horizontal);
        h.click("00");
        h.click("12");
        press(&mut h, Named::ArrowDown);
        press(&mut h, Named::ArrowUp);
        press(&mut h, Named::Enter);
        assert_eq!(
            h.messages,
            [
                Msg::Time(time(0, 25)),
                Msg::Part(TimePart::Minute),
                Msg::Time(time(12, 25)),
                Msg::Part(TimePart::Minute),
                Msg::Time(time(10, 25)),
                Msg::Time(time(8, 25)),
                Msg::Part(TimePart::Minute)
            ]
        );
    }
}

#[test]
fn factory_scaling_direct_recipe_and_constrained_slots_work_together() {
    let mut t = Theme::light();
    t.typography = t.typography.scaled(2.);
    let w = t.widgets().recipe(Recipe::Expressive);
    let mut h = ui(w.scroll_field(0..60, 20).on_change(Msg::Pick));
    assert!(h.find("20").width > 150.);
    let mut h = ui(w.scroll_time_picker(time(11, 58)).on_change(Msg::Time));
    h.resize(Size::new(220., 240.));
    let pm = h.find("PM");
    let minute = h.find("58");
    assert!(pm.x + pm.width <= 220. && minute.x + minute.width < pm.x);
    h.click("59");
    assert_eq!(h.messages, [Msg::Time(time(11, 59))]);
    let mut h = ui(w
        .time_picker(time(11, 58), TimePart::Hour)
        .recipe(Recipe::Baseline)
        .on_change(Msg::Time));
    h.find("Select time");
}

#[test]
#[ignore = "reference suite; run with --ignored"]
fn visual_references_scroll_fields() {
    for dark in [false, true] {
        let case = themed_name("scroll-fields", dark);
        let t = theme(dark).expressive();
        let show = |name: &str, content: Element<'static, Msg>, w, h| {
            let mut ui = Harness::new(
                widget::container(content).padding(16),
                Size::new(w, h),
                t.clone(),
            );
            ui.capture_at(0, &format!("{case}/{name}"));
        };
        show(
            "sizes",
            widget::row![
                field(0, false),
                scroll_field(100..=200, 144)
                    .size(ScrollFieldSize::Medium)
                    .on_change(Msg::Pick),
                scroll_field(1990..=2030, 2030)
                    .size(ScrollFieldSize::Large)
                    .on_change(Msg::Pick),
                scroll_field(1..5, 2).on_change(Msg::Pick).disabled(true)
            ]
            .spacing(12)
            .into(),
            598.,
            176.,
        );
        let build = |i| focus::scope(widget::container(field(i, true)).padding(16));
        let mut h = Harness::new(build(9), Size::new(132., 176.), t.clone());
        h.at(0);
        h.frame();
        h.move_to((64., 88.));
        h.down();
        h.move_to((64., 55.));
        h.capture_at(12, &format!("{case}/drag"));
        h.up();
        h.rebuild(build(0));
        h.at(12);
        h.capture_at(48, &format!("{case}/wrap"));
        h.rebuild(build(9));
        h.at(48);
        h.capture_at(90, &format!("{case}/reverse"));
        h.leave();
        h.capture_at(1200, &format!("{case}/settled"));
        press(&mut h, Named::Tab);
        h.capture_at(1300, &format!("{case}/focus"));
        press(&mut h, Named::Enter);
        h.capture_at(1400, &format!("{case}/entry"));
        type_text(&mut h, "99");
        press(&mut h, Named::Enter);
        // A selection suppresses the wall-clock caret in native text input.
        struct Select;
        impl iced::advanced::widget::Operation for Select {
            fn traverse(&mut self, f: &mut dyn FnMut(&mut dyn iced::advanced::widget::Operation)) {
                f(self);
            }
            fn text_input(
                &mut self,
                _: Option<&widget::Id>,
                _: iced::Rectangle,
                state: &mut dyn iced::advanced::widget::operation::TextInput,
            ) {
                state.select_all();
            }
        }
        h.operate(&mut Select);
        h.resize(Size::new(132., 200.));
        h.capture_at(1500, &format!("{case}/invalid"));

        let wheels = |format24| {
            scroll_time_picker(time(22, 30))
                .format24(format24)
                .on_change(Msg::Time)
                .on_toggle_input(Msg::Toggle)
        };
        show(
            "inline",
            widget::column![wheels(false), wheels(true)]
                .spacing(16)
                .into(),
            304.,
            336.,
        );
        show(
            "framed",
            wheels(false)
                .on_confirm(Msg::Confirm)
                .on_cancel(Msg::Cancel)
                .into(),
            336.,
            260.,
        );
        show("entry-12", numeric("10", "30", false).into(), 304., 228.);
        show(
            "entry-24-invalid",
            numeric("00", "66", true)
                .on_confirm(Msg::Confirm)
                .on_cancel(Msg::Cancel)
                .into(),
            272.,
            292.,
        );
        let dial = |format24, horizontal, part| {
            time_picker(time(18, 37), part)
                .recipe(Recipe::Expressive)
                .horizontal(horizontal)
                .format24(format24)
                .on_change(Msg::Time)
                .on_part(Msg::Part)
                .on_toggle_input(Msg::Toggle)
                .on_confirm(Msg::Confirm)
                .on_cancel(Msg::Cancel)
        };
        show(
            "dial-12",
            dial(false, false, TimePart::Hour).into(),
            336.,
            506.,
        );
        show(
            "dial-24",
            dial(true, false, TimePart::Hour).into(),
            336.,
            506.,
        );
        show(
            "horizontal",
            dial(false, true, TimePart::Minute).into(),
            592.,
            396.,
        );
        let mut large = t.clone();
        large.typography = large.typography.scaled(1.5);
        let widgets = large.widgets();
        let mut h = Harness::new(
            widget::container(
                widget::column![
                    widgets
                        .scroll_time_picker(time(11, 58))
                        .on_change(Msg::Time),
                    widgets
                        .scroll_field(["May", "June", "July"], "June")
                        .on_change(Msg::Text)
                ]
                .spacing(12),
            )
            .padding(16),
            Size::new(276., 404.),
            large,
        );
        h.capture_at(0, &format!("{case}/scaled-narrow"));
    }
}

#[test]
fn cropped_labels_never_paint_in_the_extended_targets() {
    for dark in [false, true] {
        let mut h = Harness::new(field(5, true), Size::new(100., 144.), theme(dark));
        let image = h.frame();
        let clear = image.crop(0, 0, 200, 1);
        for y in (0..24).chain(264..288) {
            assert!(image.crop(0, y, 200, 1) == clear, "row {y}");
        }
    }
}

#[test]
fn dial_tracks_one_finger_and_advances_on_release_only() {
    use touch::Event::*;
    let mut h = ui(time_picker(time(10, 5), TimePart::Hour)
        .recipe(Recipe::Expressive)
        .on_change(Msg::Time)
        .on_part(Msg::Part));
    h.resize(Size::new(360., 540.));
    let id = touch::Finger(17);
    let p = h.find("11").center();
    let q = h.find("12").center();
    h.move_to(p);
    h.event(Event::Touch(FingerPressed { id, position: p }));
    h.move_to(q);
    h.event(Event::Touch(FingerLifted {
        id: touch::Finger(18),
        position: q,
    }));
    h.event(Event::Touch(FingerLost { id, position: q }));
    assert_eq!(h.messages, [Msg::Time(time(11, 5))]);
    h.move_to(p);
    h.event(Event::Touch(FingerPressed { id, position: p }));
    h.move_to(q);
    h.event(Event::Touch(FingerMoved { id, position: q }));
    assert_eq!(h.messages.last(), Some(&Msg::Time(time(0, 5))));
    h.event(Event::Touch(FingerLifted { id, position: q }));
    assert_eq!(h.messages.last(), Some(&Msg::Part(TimePart::Minute)));
}

#[test]
fn clicking_inside_the_editor_then_leaving_restores_the_right_focus() {
    for exit in [Named::Enter, Named::Escape] {
        let mut h = ui(field(5, false));
        tap(&mut h, 50., 72.);
        tap(&mut h, 60., 72.);
        press(&mut h, exit);
        press(&mut h, Named::ArrowUp);
        assert_eq!(h.messages, [Msg::Pick(4)]);
    }
    let mut h = ui(field(5, false));
    tap(&mut h, 50., 72.);
    type_text(&mut h, "6");
    h.event(Event::Window(window::Event::Unfocused));
    press(&mut h, Named::Enter);
    press(&mut h, Named::ArrowDown);
    assert!(h.messages.is_empty());
}
