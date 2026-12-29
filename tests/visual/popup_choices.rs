//! A dynamic view can be rebuilt between press and release, or between
//! consecutive events in a single iced update.
use super::{harness::Harness, icon, input::key};
use crate::{
    Element, MenuItem, SelectOption, Theme, ToolbarAction, action_toolbar, focus, menu, select,
    text_field,
};
use iced::{
    Event, Point, Size,
    keyboard::key::Named,
    touch::{Event::*, Finger},
    widget,
};
use std::{cell::Cell, rc::Rc};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Control {
    Select,
    Menu,
    Toolbar,
}
fn controls(
    kind: Control,
    value: usize,
    same_label: bool,
    duplicate: bool,
) -> Element<'static, usize> {
    let label = if same_label || value == 1 {
        "Open"
    } else {
        "Delete"
    };
    let next = if duplicate { label } else { "Copy" };
    let explicit = same_label && !duplicate;
    match kind {
        Control::Select => {
            let field = select(
                "Action",
                [SelectOption::new(value, label), SelectOption::new(2, next)],
                None,
            )
            .on_select(std::convert::identity);
            focus::scope(if explicit {
                field.option_key(|v| *v)
            } else {
                field
            })
        }
        Control::Menu => {
            let item = MenuItem::new(label, value);
            focus::scope(menu(
                "Action",
                [
                    if explicit { item.key(value) } else { item },
                    MenuItem::new(next, 2),
                ],
            ))
        }
        Control::Toolbar => {
            let item = ToolbarAction::new(label, icon::add(), value);
            focus::scope(action_toolbar([
                if explicit { item.key(value) } else { item },
                ToolbarAction::new(next, icon::add(), 2),
            ]))
        }
    }
}
fn ready<'a, M: 'a>(content: Element<'a, M>) -> Harness<'a, M> {
    let mut h = Harness::new(
        content,
        Size::new(320., 300.),
        Theme::light().reduced_motion(true),
    );
    h.at(0);
    h.frame();
    h.tap_key(key(Named::Tab));
    h.at(1);
    h.frame();
    h
}
fn open(h: &mut Harness<'_, usize>) {
    h.tap_key(key(Named::ArrowDown));
    h.at(2);
    h.frame();
}

#[test]
fn dynamic_actions_cancel_replacement_on_mouse_keyboard_and_touch_release() {
    for kind in [Control::Select, Control::Menu, Control::Toolbar] {
        for input in ["mouse", "keyboard", "touch"] {
            for (value, keyed, duplicate) in [
                (1, false, false),
                (3, false, false),
                (3, true, false),
                (1, true, false),
                (3, false, true),
            ] {
                let mut h = ready(controls(kind, 1, keyed, duplicate));
                let position = if kind == Control::Toolbar {
                    Point::new(30., 32.)
                } else {
                    open(&mut h);
                    h.find("Open").center()
                };
                let id = Finger(2);
                match input {
                    "mouse" => {
                        h.move_to(position);
                        h.down();
                    }
                    "touch" => {
                        h.move_to(position);
                        h.event(Event::Touch(FingerPressed { id, position }));
                    }
                    _ => {
                        h.event(key(Named::Enter).press());
                    }
                }
                h.rebuild(controls(kind, value, keyed, duplicate));
                h.at(5);
                h.frame();
                match input {
                    "mouse" => h.up(),
                    "touch" => {
                        h.event(Event::Touch(FingerLifted { id, position }));
                    }
                    _ => {
                        h.event(key(Named::Enter).release());
                    }
                }
                let expected = if value == 1 { vec![1] } else { vec![] };
                assert_eq!(
                    h.messages, expected,
                    "{kind:?} {input} value {value} keyed {keyed} duplicate {duplicate}"
                );
            }
        }
    }
}

#[test]
fn held_choices_cannot_survive_reorder_removal_or_disabling() {
    for i in 0..3 {
        let mut h = ready(controls(Control::Menu, 1, false, false));
        open(&mut h);
        h.event(key(Named::Space).press());
        let mut rows = vec![MenuItem::new("Open", 1), MenuItem::new("Copy", 2)];
        match i {
            0 => rows.reverse(),
            1 => {
                rows.remove(0);
            }
            _ => rows[0] = MenuItem::new("Open", 1).disabled(true),
        }
        h.rebuild(focus::scope(menu("Action", rows)));
        h.event(key(Named::Space).release());
        assert!(h.messages.is_empty());
    }
}

#[test]
fn clearing_disabled_restores_a_menu_action() {
    let mut h = ready(focus::scope(menu(
        "Action",
        [
            MenuItem::new("Open", 1).disabled(true).disabled(false),
            MenuItem::new("Copy", 2),
        ],
    )));
    open(&mut h);
    h.tap_key(key(Named::Enter));
    assert_eq!(h.messages, [1]);
}

#[test]
fn outside_touch_dismisses_only_on_matching_lift_without_clicking_through() {
    for kind in [Control::Select, Control::Menu] {
        let mut h = ready(controls(kind, 1, false, false));
        open(&mut h);
        // Keep the desktop cursor inside the panel during a separate touch.
        let inside = h.find("Open").center();
        h.move_to(inside);
        let position = Point::new(310., 285.);
        let id = Finger(1);
        h.event(Event::Touch(FingerPressed { id, position }));
        h.event(Event::Touch(FingerLifted {
            id: Finger(2),
            position,
        }));
        h.event(Event::Touch(FingerLost { id, position }));
        h.event(Event::Touch(FingerLifted { id, position }));
        h.at(4);
        h.find("Open");
        h.event(Event::Touch(FingerPressed { id, position }));
        h.event(Event::Touch(FingerLifted { id, position }));
        h.at(300);
        h.tap_key(key(Named::Enter));
        assert!(h.messages.is_empty(), "{kind:?}");
    }
    let mut h = ready(focus::scope(widget::column![
        menu("Action", [MenuItem::new("Open", 1)]),
        widget::space().height(130),
        crate::button("Behind").on_press(9),
    ]));
    let position = h.find("Behind").center();
    open(&mut h);
    let id = Finger(5);
    h.move_to(position);
    h.event(Event::Touch(FingerPressed { id, position }));
    h.event(Event::Touch(FingerLifted { id, position }));
    assert!(h.messages.is_empty());
    h.at(400);
    h.click("Behind");
    assert_eq!(h.messages, [9]);
}

#[test]
fn large_select_mounts_only_nearby_rows_and_can_jump_to_the_end() {
    let built = Rc::new(Cell::new(0));
    let view = || {
        let built = built.clone();
        focus::scope(
            select(
                "Project",
                (0..5000).map(|i| SelectOption::new(i, format!("Project {i}")).disabled(i == 4998)),
                Some(2500),
            )
            .option_key(move |i| {
                built.set(built.get() + 1);
                *i
            })
            .on_select(std::convert::identity),
        )
    };
    let mut h = ready(view());
    assert_eq!(built.get(), 0);
    open(&mut h);
    h.find("Project 2499");
    assert!(built.get() < 32);
    built.set(0);
    for i in 3..20 {
        h.at(i);
        h.frame();
    }
    assert_eq!(built.get(), 0);
    h.tap_key(key(Named::End));
    let before = h.find("Project 4999");
    h.rebuild(view());
    h.at(30);
    assert_eq!(before, h.find("Project 4999"));
    h.tap_key(key(Named::ArrowUp));
    h.tap_key(key(Named::Enter));
    assert_eq!(h.messages, [4997]);
    assert!(built.get() < 32);
}

#[test]
fn long_suggestions_share_the_window_and_keep_the_editor_as_tab_target() {
    let mut h = ready(focus::scope(
        text_field("Project", "")
            .suggestions((0..5000).map(|i| format!("Project {i}")))
            .on_input(std::convert::identity),
    ));
    h.tap_key(key(Named::ArrowUp));
    h.find("Project 4999");
    h.tap_key(key(Named::ArrowDown));
    h.find("Project 0");
    h.tap_key(key(Named::Enter));
    assert_eq!(h.messages, ["Project 0"]);
}

#[test]
fn jumping_past_wrapped_labels_reveals_the_actual_last_row() {
    let mut h = ready(focus::scope(
        select(
            "Place",
            (0..500).map(|i| {
                let label = if i == 499 {
                    "Final".to_owned()
                } else {
                    format!("A very long description for this place in the list {i}")
                };
                SelectOption::new(i, label)
            }),
            None,
        )
        .width(155.)
        .on_select(std::convert::identity),
    ));
    open(&mut h);
    h.tap_key(key(Named::End));
    h.at(35);
    let row = h.find("Final");
    assert!(row.y > 50. && row.y + row.height <= 300.);
    h.click("Final");
    assert_eq!(h.messages, [499]);
}
