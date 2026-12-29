//! Message constructors must stay idle while a view is built, diffed or drawn.
use super::{harness::Harness, input::key};
use crate::{
    Date, DateSelection, Element, NavigationItem, Segment, SegmentSelection, Tab, Theme,
    date_picker, focus,
};
use iced::{Size, keyboard::key::Named, widget};
use std::cell::Cell;

fn ui<'a, M: 'a>(view: impl Into<Element<'a, M>>) -> Harness<'a, M> {
    Harness::configured(
        focus::scope(view),
        Size::new(700., 640.),
        Theme::light().reduced_motion(true),
    )
}

#[test]
fn selectors_accept_non_clone_values_and_defer_selection_until_activation() {
    #[derive(PartialEq)]
    struct Id(u8);
    for kind in ["tabs", "bar", "rail"] {
        let calls = Cell::new(0);
        let select = |id: Id| {
            calls.set(calls.get() + 1);
            id.0
        };
        let items = || {
            [
                NavigationItem::new(Id(1), "One", widget::space()),
                NavigationItem::new(Id(2), "Two", widget::space()).disabled(true),
            ]
        };
        let view = || -> Element<'_, u8> {
            match kind {
                "tabs" => crate::tabs(
                    [
                        Tab::new(Id(1), "One"),
                        Tab::new(Id(2), "Two").disabled(true),
                    ],
                    None,
                )
                .on_select(select)
                .into(),
                "bar" => crate::navigation_bar(items(), None)
                    .on_select(select)
                    .into(),
                _ => crate::navigation_rail(items(), None)
                    .on_select(select)
                    .into(),
            }
        };
        let mut ui = ui(view());
        ui.rebuild(focus::scope(view()));
        ui.frame();
        ui.click("Two");
        assert_eq!(calls.get(), 0, "{kind}");
        ui.tap_key(key(Named::Tab));
        ui.tap_key(key(Named::Enter));
        assert_eq!(calls.get(), 1, "{kind}");
        assert_eq!(ui.messages, [1]);
        // A second activation can reuse the message until the next rebuild.
        ui.click("One");
        assert_eq!(ui.messages, [1, 1]);
        assert_eq!(calls.get(), 1);
        ui.rebuild(focus::scope(view()));
        ui.click("One");
        assert_eq!(calls.get(), 2);
        assert_eq!(ui.messages, [1, 1, 1]);
    }
}

#[test]
fn segment_changes_are_constructed_only_for_the_pressed_option() {
    let calls = Cell::new(0);
    let mut ui = ui(crate::segmented_buttons(
        [
            Segment::new(1, "One"),
            Segment::new(2, "Two"),
            Segment::new(3, "Three").disabled(true),
        ],
        SegmentSelection::Multiple(vec![1]),
    )
    .on_change(|selection| {
        calls.set(calls.get() + 1);
        selection
    }));
    ui.click("Three");
    assert_eq!(calls.get(), 0);
    ui.click("Two");
    assert_eq!(calls.get(), 1);
    assert_eq!(ui.messages, [SegmentSelection::Multiple(vec![1, 2])]);
}

#[test]
fn search_defers_clear_until_the_close_icon_is_pressed() {
    let calls = Cell::new(0);
    let view = |open, value| {
        crate::search_bar("Find", value)
            .open(open)
            .width(420)
            .on_input(|s| {
                calls.set(calls.get() + 1);
                s
            })
    };
    let mut ui = ui(view(false, ""));
    ui.rebuild(focus::scope(view(false, "query")));
    ui.rebuild(focus::scope(view(true, "query")));
    ui.at(0);
    ui.at(300);
    assert_eq!(calls.get(), 0);
    ui.move_to((392., 28.));
    ui.down();
    ui.up();
    assert_eq!(calls.get(), 1);
    assert_eq!(ui.messages, [""]);
}

#[derive(Debug, Clone, PartialEq)]
enum Action {
    Select(DateSelection),
    Confirm(DateSelection),
    Month(Date),
    Input(String),
}

fn day(n: u8) -> Date {
    Date::new(2026, 12, n).unwrap()
}
fn single(n: u8) -> DateSelection {
    DateSelection::Single(Some(day(n)))
}

#[test]
fn calendar_defers_day_month_year_and_confirmation_callbacks() {
    let calls = Cell::new(0);
    let record = |action| {
        calls.set(calls.get() + 1);
        action
    };
    let picker = |years| {
        date_picker(day(1), single(1))
            .date_enabled(|d| d != day(2))
            .years(years)
            .on_select(|s| record(Action::Select(s)))
            .on_month(|d| record(Action::Month(d)))
            .on_confirm(|s| record(Action::Confirm(s)))
    };
    let mut ui = ui(picker(false));
    ui.frame();
    ui.click("2");
    assert_eq!(calls.get(), 0);
    ui.click("3");
    ui.tap_key(key(Named::PageDown));
    ui.click("OK");
    assert_eq!(
        ui.messages,
        [
            Action::Select(single(3)),
            Action::Month(Date::new(2027, 1, 1).unwrap()),
            Action::Confirm(single(1)),
        ]
    );
    ui.rebuild(focus::scope(picker(true)));
    assert_eq!(calls.get(), 3);
    ui.click("2027");
    assert_eq!(
        ui.messages.last(),
        Some(&Action::Month(Date::new(2027, 12, 1).unwrap()))
    );
    assert_eq!(calls.get(), 4);
}

#[test]
fn manual_dates_defer_valid_submit_and_apply_and_reject_invalid_values() {
    for confirm in [false, true] {
        let calls = Cell::new(0);
        let picker = |value| {
            let picker = date_picker(day(1), single(1))
                .input_mode(true)
                .input(value, Action::Input)
                .on_select(|s| {
                    calls.set(calls.get() + 1);
                    Action::Select(s)
                });
            if confirm {
                picker.on_confirm(|s| {
                    calls.set(calls.get() + 1);
                    Action::Confirm(s)
                })
            } else {
                picker
            }
        };
        let label = if confirm { "OK" } else { "Apply" };
        let mut ui = ui(picker("2026-12-32"));
        ui.tap_key(key(Named::Tab));
        ui.tap_key(key(Named::Enter));
        ui.click(label);
        assert!(ui.messages.is_empty());
        ui.rebuild(focus::scope(picker("2026-12-03")));
        assert_eq!(calls.get(), 0);
        ui.tap_key(key(Named::Tab));
        ui.tap_key(key(Named::Enter));
        ui.click(label);
        let expected = if confirm {
            Action::Confirm(single(3))
        } else {
            Action::Select(single(3))
        };
        assert_eq!(ui.messages, [expected.clone(), expected]);
        assert_eq!(calls.get(), 2);
    }
}

#[test]
fn docked_calendar_waits_for_input_and_closes_only_after_confirmation() {
    let calls = Cell::new(0);
    let view = |selection| {
        crate::docked_date_picker(
            widget::text("Choose date"),
            date_picker(day(1), selection)
                .on_select(|s| {
                    calls.set(calls.get() + 1);
                    Action::Select(s)
                })
                .on_confirm(|s| {
                    calls.set(calls.get() + 1);
                    Action::Confirm(s)
                }),
        )
    };
    let mut ui = ui(view(single(1)));
    ui.frame();
    assert_eq!(calls.get(), 0);
    ui.click("Choose date");
    ui.at(0);
    ui.click("3");
    ui.rebuild(focus::scope(view(single(3))));
    ui.at(1);
    assert_eq!(calls.get(), 1);
    let ok = ui.find("OK").center();
    ui.click("OK");
    ui.at(2);
    // The former OK location is now outside the closed trigger.
    ui.move_to(ok);
    ui.down();
    ui.up();
    assert_eq!(calls.get(), 2);
    assert_eq!(
        ui.messages,
        [Action::Select(single(3)), Action::Confirm(single(3))]
    );
}
