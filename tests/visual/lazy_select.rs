//! Runtime contracts for deferred select popups.
use super::{harness::Harness, input::key, theme, themed_name};
use crate::{Element, SelectOption, Theme, button, focus, select};
use iced::{
    Event, Size,
    keyboard::{self, key::Named},
    mouse, widget, window,
};

fn view(selected: Option<usize>, offset: usize, disabled: bool) -> Element<'static, usize> {
    let options = (0..100).map(|i| {
        let label = match i {
            0 => "Locked".into(),
            71 => "Zürich · locked".into(),
            72 => "Zürich".into(),
            89 => "Zagreb".into(),
            91 => "Oslo".into(),
            _ => format!("Office {i:02}"),
        };
        SelectOption::new(i + offset, label).disabled(matches!(i, 0 | 3 | 71 | 99))
    });
    focus::scope(
        widget::container(
            widget::column![
                select("Destination", options, selected)
                    .disabled(disabled)
                    .on_select(std::convert::identity),
                button("Next").on_press(999),
            ]
            .spacing(8),
        )
        .padding(16),
    )
}

fn ui(selected: Option<usize>) -> Harness<'static, usize> {
    let mut ui = Harness::new(
        view(selected, 0, false),
        Size::new(320., 352.),
        Theme::light().reduced_motion(true),
    );
    ui.at(0);
    ui.frame();
    ui
}
fn press(h: &mut Harness<'_, usize>, key_name: Named) {
    h.tap_key(key(key_name));
}
fn type_key(h: &mut Harness<'_, usize>, text: &str) {
    h.tap_key(key(keyboard::Key::Character(text.into())).text(text));
}
fn open(h: &mut Harness<'_, usize>, dir: Named) {
    press(h, Named::Tab);
    press(h, dir);
    h.at(1);
}

#[test]
fn keyboard_entry_reveals_the_selected_enabled_row_and_skips_disabled_options() {
    for (selected, direction, expected) in [
        (Some(72), Named::ArrowDown, 72),
        (Some(72), Named::ArrowUp, 98),
        (Some(71), Named::ArrowDown, 1),
        (None, Named::Enter, 1),
        (Some(88), Named::Space, 88),
        (Some(222), Named::ArrowDown, 1),
    ] {
        let mut h = ui(selected);
        open(&mut h, direction);
        if expected == 72 {
            // The selected label also occurs in the trigger. Inspect the neighbor.
            assert!(h.find("Zürich · locked").y > 70.);
        }
        press(&mut h, Named::Enter);
        assert_eq!(h.messages, [expected]);
    }
}

#[test]
fn typeahead_and_scroll_position_survive_rebuild_and_use_current_values() {
    let mut h = ui(Some(2));
    open(&mut h, Named::ArrowDown);
    type_key(&mut h, "Z");
    type_key(&mut h, "Ü");
    h.at(60);
    let before = h.find("Zürich");
    h.rebuild(view(Some(1002), 1000, false));
    h.at(90);
    assert_eq!(h.find("Zürich"), before);
    type_key(&mut h, "r");
    press(&mut h, Named::Enter);
    assert_eq!(h.messages, [1072]);
    h.at(500);
    press(&mut h, Named::ArrowDown);
    h.at(501);
    type_key(&mut h, "z");
    type_key(&mut h, "z");
    h.at(520);
    h.click("Zagreb");
    assert_eq!(h.messages, [1072, 1089]);
}

#[test]
fn pointer_scroll_and_dismissal_do_not_leave_stale_focus_or_forward_clicks() {
    let mut h = ui(None);
    h.click("Destination");
    h.at(1);
    h.click("Locked");
    let before = h.find("Office 02");
    h.move_to(before.center());
    h.event(Event::Mouse(mouse::Event::WheelScrolled {
        delta: mouse::ScrollDelta::Lines { x: 0., y: -1. },
    }));
    h.at(2);
    assert!(h.find("Office 02").y < before.y);
    h.move_to((300., 180.));
    h.down();
    h.up();
    h.at(400);
    assert!(h.messages.is_empty());
    h.click("Destination");
    h.at(401);
    assert_eq!(before, h.find("Office 02"));
    h.click("Office 02");
    assert_eq!(h.messages, [2]);
}

#[test]
fn close_reopen_disable_and_tab_return_to_the_correct_control() {
    let mut h = ui(Some(1));
    open(&mut h, Named::ArrowDown);
    press(&mut h, Named::End);
    press(&mut h, Named::Escape);
    h.at(30);
    press(&mut h, Named::ArrowDown);
    h.at(40);
    press(&mut h, Named::Enter);
    assert_eq!(h.messages, [1]);
    h.at(300);
    press(&mut h, Named::ArrowDown);
    h.at(310);
    // Tab cycles inside the popup. After acceptance the next Tab
    // advances from the invoker to its sibling.
    press(&mut h, Named::Tab);
    press(&mut h, Named::Enter);
    assert_eq!(h.messages, [1, 2]);
    h.at(315);
    press(&mut h, Named::Tab);
    press(&mut h, Named::Enter);
    assert_eq!(h.messages, [1, 2, 999]);
    press(&mut h, Named::Tab);
    press(&mut h, Named::ArrowUp);
    h.at(320);
    h.rebuild(view(Some(1), 0, true));
    h.at(330);
    press(&mut h, Named::Enter);
    assert_eq!(h.messages, [1, 2, 999]);
    press(&mut h, Named::Tab);
    press(&mut h, Named::Enter);
    assert_eq!(h.messages, [1, 2, 999, 999]);
}

#[test]
fn closed_and_open_views_do_not_clone_values_until_activation() {
    use std::{cell::Cell, rc::Rc};
    #[derive(PartialEq)]
    struct Choice(usize, Rc<Cell<usize>>);
    impl Clone for Choice {
        fn clone(&self) -> Self {
            self.1.set(self.1.get() + 1);
            Self(self.0, self.1.clone())
        }
    }
    let count = Rc::new(Cell::new(0));
    let make = || {
        let choices =
            (0..50).map(|i| SelectOption::new(Choice(i, count.clone()), format!("Entry {i}")));
        focus::scope(select("Choice", choices, None).on_select(|v| v.0))
    };
    let mut h = Harness::new(
        make(),
        Size::new(320., 440.),
        Theme::light().reduced_motion(true),
    );
    h.frame();
    open(&mut h, Named::ArrowDown);
    h.rebuild(make());
    h.at(2);
    press(&mut h, Named::End);
    assert_eq!(count.get(), 0);
    press(&mut h, Named::Enter);
    assert_eq!(h.messages, [49]);
    assert_eq!(count.get(), 1);
}

fn reversal(dark: bool, capture: bool) {
    let case = themed_name("select-lifecycle", dark);
    let mut h = Harness::new(
        view(Some(2), 0, false),
        Size::new(320., 352.),
        theme(dark).expressive(),
    );
    h.at(0);
    h.frame();
    open(&mut h, Named::ArrowDown);
    h.at(550);
    type_key(&mut h, "Z");
    h.at(800);
    let scrolled = h.frame();
    if capture {
        h.capture(&format!("{case}/scrolled"));
    }
    press(&mut h, Named::Escape);
    h.at(800);
    h.rebuild(view(Some(2), 0, false));
    h.at(860);
    let exiting = h.frame();
    assert!(scrolled != exiting);
    if capture {
        h.capture(&format!("{case}/exit"));
    }
    press(&mut h, Named::ArrowDown);
    h.at(860);
    h.at(925);
    if capture {
        h.capture(&format!("{case}/reopening"));
    }
    h.at(1500);
    h.find("Office 01");
    if capture {
        h.capture(&format!("{case}/reopened"));
    }
    press(&mut h, Named::Enter);
    assert_eq!(h.messages, [2]);
    h.at(1510);
    h.at(2300);
    assert_eq!(h.at(2400), window::RedrawRequest::Wait);
}

#[test]
fn interrupted_select_exit_reopens_and_becomes_idle() {
    reversal(false, false);
}

#[test]
fn row_text_never_overlaps_visible_background_during_reversal() {
    // Vary the ink above and below the popup independently. The same
    // region must never show both labels in a single frame.
    let frames = |theme: Theme, row: &str, behind: &str| {
        let choices = [SelectOption::new(0, row), SelectOption::new(1, "Two")];
        let mut h = Harness::configured(
            focus::scope(widget::column![
                select("Choice", choices, None).on_select(std::convert::identity),
                button(behind).on_press(2),
            ]),
            Size::new(280., 240.),
            theme,
        );
        h.at(0);
        h.frame();
        open(&mut h, Named::ArrowDown);
        h.at(700);
        let mut frames = Vec::new();
        for t in [700, 735, 760, 815, 830, 840, 844, 875, 930, 1500] {
            match t {
                700 => press(&mut h, Named::Escape),
                844 => press(&mut h, Named::ArrowDown),
                _ => {}
            }
            h.at(t);
            frames.push(h.frame().crop(16, 160, 160, 44));
        }
        frames
    };
    for theme in [Theme::light(), Theme::dark().expressive()] {
        let original = frames(theme.clone(), "One", "Next");
        let other_row = frames(theme.clone(), "Changed", "Next");
        let other_host = frames(theme, "One", "Back");
        assert!(original != other_row && original != other_host);
        for (i, image) in original.iter().enumerate() {
            assert!(
                *image == other_row[i] || *image == other_host[i],
                "both labels visible at frame {i}"
            );
        }
    }
}

#[test]
#[ignore = "reference suite; run with --ignored"]
fn visual_references_select_lifecycle() {
    for dark in [false, true] {
        reversal(dark, true);
    }
}
