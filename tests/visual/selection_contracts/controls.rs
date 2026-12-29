use super::super::{harness::Harness, input::key};
use crate::{Element, Theme, button, checkbox, filter_chip, focus, radio, switch};
use iced::{
    Color, Event, Point, Size,
    advanced::widget::operation::scrollable::{AbsoluteOffset, scroll_to},
    keyboard::key::Named,
    touch::{Event::*, Finger},
    widget, window,
    window::RedrawRequest::{NextFrame, Wait},
};

const SIZE: Size = Size::new(240., 100.);
const CONTROLS: [&str; 3] = ["checkbox", "radio", "switch"];
const ANIMATED: [&str; 7] = [
    "checkbox", "mixed", "radio", "switch", "chip", "segment", "toggle",
];

fn control(kind: &str, selected: bool, disabled: bool) -> Element<'static, bool> {
    match kind {
        "checkbox" | "mixed" => checkbox(kind == "checkbox" && selected)
            .indeterminate(kind == "mixed" && selected)
            .label("Option")
            .on_toggle(|v| v)
            .disabled(disabled)
            .into(),
        "radio" => radio("Option", true, Some(selected))
            .on_select(|v| v)
            .disabled(disabled)
            .into(),
        "switch" => switch(selected)
            .label("Option")
            .on_toggle(|v| v)
            .disabled(disabled)
            .into(),
        "chip" => filter_chip("Option", selected).on_press(!selected).into(),
        "segment" => crate::segmented_buttons(
            [crate::Segment::new(true, "Option")],
            crate::SegmentSelection::Single(Some(selected)),
        )
        .on_change(|_| true)
        .into(),
        "toggle" => button("Option")
            .expressive(true)
            .selected(selected)
            .on_press(!selected)
            .into(),
        _ => unreachable!(),
    }
}

fn scrolled(kind: &str, selected: bool) -> Element<'static, bool> {
    focus::scope(
        widget::scrollable(widget::column![
            widget::space().height(300).width(200),
            control(kind, selected, false),
            widget::space().height(100),
        ])
        .height(100)
        .id("options"),
    )
}

fn scroll(ui: &mut Harness<'_, bool>, offset: f32) {
    ui.operate(&mut scroll_to(
        widget::Id::new("options"),
        AbsoluteOffset {
            x: None,
            y: Some(offset),
        },
    ));
}

#[test]
fn hidden_selection_changes_need_no_frames_and_are_settled_on_return() {
    for theme in [
        Theme::light(),
        Theme::light().expressive(),
        Theme::light().reduced_motion(true),
    ] {
        for kind in ANIMATED {
            let mut ui = Harness::new(scrolled(kind, false), SIZE, theme.clone());
            ui.at(0);
            ui.frame();
            assert_eq!(ui.at(500), Wait);
            ui.rebuild(scrolled(kind, true));
            assert_eq!(ui.at(501), Wait, "{kind} while clipped");
            scroll(&mut ui, 300.);
            let mut fresh = Harness::new(scrolled(kind, true), SIZE, theme.clone());
            scroll(&mut fresh, 300.);
            assert!(ui.frame() == fresh.frame(), "{kind} first visible draw");
            assert_eq!(ui.at(502), Wait, "{kind} on return");
            assert!(ui.messages.is_empty());
        }
    }
}

#[test]
fn partial_selection_animates_until_fully_clipped_even_mid_transition() {
    for kind in ANIMATED {
        let theme = Theme::light().expressive();
        let mut ui = Harness::new(scrolled(kind, false), SIZE, theme.clone());
        scroll(&mut ui, 224.); // Top 24px of the target are visible.
        ui.at(0);
        ui.frame();
        ui.rebuild(scrolled(kind, true));
        assert_eq!(ui.at(1), NextFrame, "{kind} should start");
        let start = ui.frame();
        assert_eq!(ui.at(41), NextFrame, "{kind} should continue");
        assert!(ui.frame() != start, "{kind} should change visibly");
        scroll(&mut ui, 0.);
        assert_eq!(ui.at(42), Wait, "{kind} after scrolling out");
        scroll(&mut ui, 300.);
        let mut fresh = Harness::new(scrolled(kind, true), SIZE, theme);
        scroll(&mut fresh, 300.);
        assert!(
            ui.frame() == fresh.frame(),
            "{kind} after interrupted transition"
        );
        assert_eq!(ui.at(43), Wait);
    }
}

#[test]
fn scrolling_out_settles_press_feedback_and_cancels_the_held_pointer() {
    for kind in ["checkbox", "radio", "switch", "chip", "toggle"] {
        let mut ui = Harness::new(scrolled(kind, false), SIZE, Theme::light().expressive());
        scroll(&mut ui, 300.);
        ui.frame();
        ui.move_to((24., 20.));
        ui.down();
        ui.at(20);
        scroll(&mut ui, 0.);
        assert_eq!(ui.at(21), Wait, "{kind} press feedback");
        scroll(&mut ui, 300.);
        ui.up();
        assert!(ui.messages.is_empty(), "{kind} stale release");
        ui.down();
        ui.up();
        assert_eq!(ui.messages, [true], "{kind} fresh press");
    }
}

#[test]
fn scrolling_out_cancels_a_held_key_without_losing_focus() {
    for kind in ["checkbox", "radio", "switch", "chip", "toggle"] {
        let mut ui = Harness::new(scrolled(kind, false), SIZE, Theme::light().expressive());
        scroll(&mut ui, 300.);
        ui.frame();
        ui.tap_key(key(Named::Tab));
        ui.event(key(Named::Space).press());
        ui.at(20);
        scroll(&mut ui, 0.);
        assert_eq!(ui.at(21), Wait, "{kind} keyboard feedback");
        scroll(&mut ui, 300.);
        ui.event(key(Named::Space).release());
        assert!(ui.messages.is_empty(), "{kind} stale release");
        ui.tap_key(key(Named::Space));
        assert_eq!(ui.messages, [true], "{kind} fresh press");
    }
}

const OWNER: Finger = Finger(1);
const OTHER: Finger = Finger(2);
const TARGET: Point = Point::new(24., 24.);

fn press(ui: &mut Harness<'_, bool>, id: Finger, position: Point) {
    // iced_winit also supplies the contact position as the current cursor.
    ui.move_to(position);
    ui.event(Event::Touch(FingerPressed { id, position }));
}
fn lift(ui: &mut Harness<'_, bool>, id: Finger, position: Point) {
    ui.move_to(position);
    ui.event(Event::Touch(FingerLifted { id, position }));
}
fn drag(ui: &mut Harness<'_, bool>, id: Finger, position: Point) {
    ui.move_to(position);
    ui.event(Event::Touch(FingerMoved { id, position }));
}

#[test]
fn touch_activates_scrolled_controls_once_for_the_owning_finger() {
    for kind in CONTROLS {
        let mut ui = Harness::new(scrolled(kind, false), SIZE, Theme::light());
        scroll(&mut ui, 300.);
        press(&mut ui, OWNER, TARGET);
        ui.tap_key(key(Named::Space));
        press(&mut ui, OTHER, TARGET);
        // Move the second finger away without scrolling the first out of view.
        drag(&mut ui, OTHER, Point::new(180., TARGET.y));
        ui.event(Event::Touch(FingerLost {
            id: OTHER,
            position: TARGET,
        }));
        lift(&mut ui, OTHER, TARGET);
        ui.up();
        assert!(ui.messages.is_empty(), "{kind} stolen press");
        lift(&mut ui, OWNER, TARGET);
        lift(&mut ui, OWNER, TARGET);
        assert_eq!(ui.messages, [true], "{kind} matching release");
        let label = ui.find("Option").center();
        press(&mut ui, OWNER, label);
        lift(&mut ui, OWNER, label);
        assert_eq!(ui.messages, [true, true], "{kind} label");
    }
}

#[test]
fn lost_moved_disabled_and_interrupted_contacts_do_not_activate() {
    for kind in CONTROLS {
        let make = |disabled| focus::scope(control(kind, false, disabled));
        let mut ui = Harness::new(make(false), SIZE, Theme::light());
        let away = Point::new(210., 75.);
        press(&mut ui, OWNER, TARGET);
        ui.event(Event::Touch(FingerLost {
            id: OWNER,
            position: TARGET,
        }));
        lift(&mut ui, OWNER, TARGET);
        press(&mut ui, OWNER, TARGET);
        drag(&mut ui, OWNER, away);
        lift(&mut ui, OWNER, TARGET);
        press(&mut ui, OWNER, TARGET);
        lift(&mut ui, OWNER, away);
        press(&mut ui, OWNER, TARGET);
        ui.event(Event::Window(window::Event::Unfocused));
        lift(&mut ui, OWNER, TARGET);
        press(&mut ui, OWNER, TARGET);
        ui.rebuild(make(true));
        ui.rebuild(make(false));
        lift(&mut ui, OWNER, TARGET);
        ui.rebuild(make(true));
        press(&mut ui, OWNER, TARGET);
        lift(&mut ui, OWNER, TARGET);
        assert!(ui.messages.is_empty(), "{kind} cancelled");
        ui.rebuild(make(false));
        press(&mut ui, OWNER, TARGET);
        lift(&mut ui, OWNER, TARGET);
        assert_eq!(ui.messages, [true], "{kind} recovers");
    }
}

#[test]
fn touch_respects_the_controlled_value_and_selected_radio_no_op() {
    for (kind, expected) in [
        ("checkbox", Some(false)),
        ("mixed", Some(true)),
        ("switch", Some(false)),
        ("radio", None),
    ] {
        let mut ui = Harness::new(control(kind, true, false), SIZE, Theme::light());
        press(&mut ui, OWNER, TARGET);
        lift(&mut ui, OWNER, TARGET);
        assert_eq!(ui.messages, expected.as_slice(), "{kind}");
    }
}

#[test]
fn switch_drag_previews_position_and_only_commits_a_changed_side_on_lift() {
    for mut theme in [
        Theme::light(),
        Theme::light().expressive(),
        Theme::light().reduced_motion(true),
    ] {
        // Hold the thumb black across the entire drag to isolate its geometry.
        theme.colors.on_surface_variant = Color::BLACK;
        theme.colors.primary_container = Color::BLACK;
        theme.colors.on_primary = Color::BLACK;
        theme.colors.outline = Color::BLACK;
        let thumb = |ui: &mut Harness<'_, bool>| {
            let image = ui.frame();
            [19, 34, 49].map(|x| {
                let i = ((48 * image.width + 2 * x) * 4) as usize;
                image.pixels[i..i + 3] == [0; 3]
            })
        };
        for checked in [false, true] {
            let mut ui = Harness::new(control("switch", checked, false), SIZE, theme.clone());
            let (from, to) = if checked { (44., 24.) } else { (24., 44.) };
            let start = Point::new(from, 24.);
            let end = Point::new(to, 24.);
            ui.frame();
            press(&mut ui, OWNER, start);
            ui.at(500);
            assert_eq!(thumb(&mut ui), [!checked, true, checked]);
            drag(&mut ui, OWNER, Point::new(34., 24.));
            assert_eq!(thumb(&mut ui), [false, true, false]);
            drag(&mut ui, OWNER, end);
            assert_eq!(thumb(&mut ui), [checked, true, !checked]);
            drag(&mut ui, OTHER, start);
            assert_eq!(thumb(&mut ui), [checked, true, !checked]);
            lift(&mut ui, OWNER, start);
            assert!(ui.messages.is_empty(), "returned to start");
            press(&mut ui, OWNER, start);
            drag(&mut ui, OWNER, end);
            ui.event(Event::Touch(FingerLost {
                id: OWNER,
                position: end,
            }));
            lift(&mut ui, OWNER, end);
            ui.at(3000);
            let mut fresh = Harness::new(control("switch", checked, false), SIZE, theme.clone());
            assert!(ui.frame() == fresh.frame(), "lost drag must settle");
            assert_eq!(ui.at(3016), Wait);
            press(&mut ui, OWNER, start);
            drag(&mut ui, OWNER, end);
            assert!(ui.messages.is_empty());
            lift(&mut ui, OWNER, end);
            assert_eq!(ui.messages, [!checked]);
        }
    }
}
