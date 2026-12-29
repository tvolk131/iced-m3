use super::{Harness, key};
use crate::{Element, RadioGroup, RadioOption, Theme, button, focus, radio_group};
use iced::{
    Event, Size,
    advanced::widget::{
        Operation,
        operation::{self, Outcome, focusable},
    },
    keyboard::{self, Modifiers, key::Named},
    widget,
};

fn choices(selected: Option<u8>) -> RadioGroup<'static, u8, u8> {
    radio_group(
        [
            RadioOption::new(0, "First disabled").disabled(true),
            RadioOption::new(1, "Daily"),
            RadioOption::new(2, "Unavailable").disabled(true),
            RadioOption::new(3, "Weekly"),
            RadioOption::new(4, "Monthly"),
            RadioOption::new(5, "Last disabled").disabled(true),
        ],
        selected,
    )
    .on_select(|value| value)
}

fn ui(content: impl Into<Element<'static, u8>>) -> Harness<'static, u8> {
    Harness::configured(focus::scope(content), Size::new(320., 400.), Theme::light())
}

// Native operations see every enabled radio even though Tab sees a single stop.
fn focused(ui: &mut Harness<'_, u8>) -> Option<usize> {
    let mut count = focusable::count();
    ui.operate(&mut operation::black_box(&mut count));
    let Outcome::Some(count) = count.finish() else {
        panic!("missing focus count");
    };
    count.focused
}

#[test]
fn tab_enters_at_the_selection_or_the_directional_edge_without_selecting() {
    for (selected, forward, reverse) in [(None, 0, 2), (Some(2), 0, 2), (Some(3), 1, 1)] {
        let mut ui = ui(widget::column![
            choices(selected),
            button("After").on_press(9)
        ]);
        ui.tap_key(key(Named::Tab));
        assert_eq!(focused(&mut ui), Some(forward));
        ui.tap_key(key(Named::End));
        ui.tap_key(key(Named::Tab));
        assert_eq!(focused(&mut ui), Some(3));
        ui.tap_key(key(Named::Tab).modifiers(Modifiers::SHIFT));
        assert_eq!(focused(&mut ui), Some(reverse));
        ui.tap_key(key(Named::Tab).modifiers(Modifiers::SHIFT));
        assert_eq!(focused(&mut ui), Some(3));
        ui.tap_key(key(Named::Tab));
        assert_eq!(focused(&mut ui), Some(forward));
        assert!(ui.messages.is_empty());
    }
}

#[test]
fn initial_reverse_entry_and_explicit_activation_are_separate() {
    let mut ui = ui(choices(None));
    ui.tap_key(key(Named::Tab).modifiers(Modifiers::SHIFT));
    assert!(ui.messages.is_empty());
    ui.event(key(Named::Space).press());
    assert!(ui.messages.is_empty());
    ui.event(key(Named::Space).release());
    assert_eq!(ui.messages, [4]);
}

#[test]
fn a_changed_selection_affects_the_next_entry_without_stealing_focus() {
    let view = |selected| widget::column![choices(selected), button("After").on_press(9)];
    let mut ui = ui(view(Some(1)));
    ui.tap_key(key(Named::Tab));
    ui.rebuild(focus::scope(view(Some(4))));
    assert_eq!(focused(&mut ui), Some(0));
    ui.tap_key(key(Named::Tab));
    ui.tap_key(key(Named::Enter));
    assert_eq!(ui.messages, [9]);
    ui.tap_key(key(Named::Tab).modifiers(Modifiers::SHIFT));
    assert_eq!(focused(&mut ui), Some(2));
    ui.rebuild(focus::scope(view(None)));
    ui.tap_key(key(Named::Tab));
    ui.tap_key(key(Named::Tab));
    assert_eq!(focused(&mut ui), Some(0));
    assert_eq!(ui.messages, [9]);
}

#[test]
fn arrows_select_on_each_press_including_repeats_and_wrap_past_disabled_choices() {
    let mut ui = ui(choices(Some(1)));
    ui.tap_key(key(Named::Tab));
    for (arrow, steps) in [
        (Named::ArrowDown, &[(3, 1), (4, 2), (1, 0)][..]),
        (Named::ArrowLeft, &[(4, 2)]),
        (Named::ArrowUp, &[(3, 1)]),
        (Named::ArrowRight, &[(4, 2)]),
    ] {
        for (step, &(expected, index)) in steps.iter().enumerate() {
            let mut press = key(arrow).press();
            if let Event::Keyboard(keyboard::Event::KeyPressed { repeat, .. }) = &mut press {
                *repeat = step > 0;
            }
            ui.event(press);
            assert_eq!(ui.messages, [expected], "{arrow:?}");
            ui.messages.clear();
            assert_eq!(focused(&mut ui), Some(index));
            ui.rebuild(focus::scope(choices(Some(expected))));
        }
        ui.event(key(arrow).release());
        ui.tap_key(key(Named::Space));
        ui.tap_key(key(Named::Enter));
        assert!(ui.messages.is_empty());
    }
}

#[test]
fn other_keys_and_returning_to_the_current_value_do_not_select() {
    let mut ui = ui(choices(Some(3)));
    ui.tap_key(key(Named::ArrowDown));
    ui.tap_key(key(Named::Tab));
    ui.tap_key(key(Named::ArrowDown).modifiers(Modifiers::SHIFT));
    assert_eq!(focused(&mut ui), Some(1));
    ui.tap_key(key(Named::Home));
    assert_eq!(focused(&mut ui), Some(0));
    ui.event(key(Named::Space).press());
    ui.tap_key(key(Named::ArrowRight));
    ui.event(key(Named::Space).release());
    assert_eq!(focused(&mut ui), Some(1));
    assert!(ui.messages.is_empty());
}

#[test]
fn an_arrow_requires_a_different_enabled_destination() {
    for group in [
        choices(None).disabled(true),
        radio_group([RadioOption::new(1, "Read only")], None),
        radio_group([RadioOption::new(1, "Only")], None).on_select(|value| value),
    ] {
        let mut ui = ui(group);
        ui.tap_key(key(Named::Tab));
        ui.tap_key(key(Named::ArrowRight));
        ui.tap_key(key(Named::ArrowUp));
        assert!(ui.messages.is_empty());
    }
}
