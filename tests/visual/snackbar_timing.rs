use super::harness::Harness;
use crate::{Element, Theme, snackbar};
use iced::{Event, Length, Size, widget, window};

#[derive(Clone, Debug, PartialEq)]
enum Message {
    Expired,
}

fn scene(id: Option<u64>, pause: Option<bool>) -> Element<'static, Message> {
    snackbar::host(
        widget::space().width(Length::Fill).height(Length::Fill),
        id.map(|id| {
            let notice = snackbar("Saved").id(id).on_dismiss(Message::Expired);
            match pause {
                Some(pause) => notice.pause_on_window_blur(pause),
                None => notice,
            }
        }),
    )
}

fn ui(id: Option<u64>, pause: Option<bool>) -> Harness<'static, Message> {
    let mut ui = Harness::configured(scene(id, pause), Size::new(600., 400.), Theme::light());
    ui.frame();
    ui.at(0);
    ui
}

fn focus(ui: &mut Harness<'_, Message>, focused: bool) {
    ui.event(Event::Window(if focused {
        window::Event::Focused
    } else {
        window::Event::Unfocused
    }));
}

#[test]
fn snackbar_timing_default_expires_unfocused_including_new_and_replaced_notices() {
    for initial in [None, Some(1)] {
        for replace in [false, true] {
            if initial.is_none() && !replace {
                continue;
            }
            for skip_redraws in [false, true] {
                let mut ui = ui(initial, None);
                ui.at(1000);
                focus(&mut ui, false);
                if replace {
                    ui.rebuild(scene(Some(2), None));
                    ui.at(1000);
                }
                let deadline = if replace { 5000 } else { 4000 };
                if !skip_redraws {
                    ui.at(deadline - 1);
                    assert!(ui.messages.is_empty());
                }
                ui.at(deadline + if skip_redraws { 60000 } else { 0 });
                assert_eq!(ui.messages, [Message::Expired]);
                focus(&mut ui, true);
                ui.at(70000);
                assert_eq!(ui.messages, [Message::Expired], "Dismiss exactly once");
                assert_eq!(ui.at(71000), window::RedrawRequest::Wait);
            }
        }
    }
}

#[test]
fn snackbar_timing_opt_in_preserves_remaining_time_across_blur_and_rebuild() {
    for replace in [false, true] {
        let mut ui = ui(Some(1), Some(true));
        ui.at(1000);
        focus(&mut ui, false);
        ui.rebuild(scene(Some(if replace { 2 } else { 1 }), Some(true)));
        ui.at(1000);
        assert_eq!(ui.at(61000), window::RedrawRequest::Wait);
        assert!(ui.messages.is_empty());
        focus(&mut ui, true);
        let deadline = if replace { 65000 } else { 64000 };
        ui.at(deadline - 1);
        assert!(ui.messages.is_empty(), "Resume the remaining duration");
        ui.at(deadline);
        assert_eq!(ui.messages, [Message::Expired]);
    }
}

#[test]
fn snackbar_timing_hover_pauses_but_stale_hover_cannot_pause_an_unfocused_window() {
    let mut ui = ui(Some(1), None);
    ui.at(1000);
    let label = ui.find("Saved").center();
    ui.move_to(label);
    ui.at(11000);
    assert!(ui.messages.is_empty());
    // Alt-Tab need not move the pointer or produce CursorLeft.
    focus(&mut ui, false);
    ui.at(13999);
    assert!(ui.messages.is_empty());
    ui.at(14000);
    assert_eq!(ui.messages, [Message::Expired]);
}

#[test]
fn snackbar_timing_policy_changes_do_not_restart_the_countdown() {
    let mut ui = ui(Some(1), Some(true));
    ui.at(1000);
    focus(&mut ui, false);
    ui.at(11000);
    ui.rebuild(scene(Some(1), Some(false)));
    ui.at(11000);
    ui.at(12000);
    ui.rebuild(scene(Some(1), Some(true)));
    ui.at(12000);
    ui.at(22000);
    assert!(ui.messages.is_empty());
    focus(&mut ui, true);
    ui.at(23999);
    assert!(ui.messages.is_empty());
    ui.at(24000);
    assert_eq!(ui.messages, [Message::Expired]);
}

fn actionable(notice: crate::snackbar::Snackbar<&'static str>) -> Element<'static, &'static str> {
    crate::focus::scope(snackbar::host(
        widget::container(crate::button("Before").on_press("before"))
            .width(Length::Fill)
            .height(Length::Fill),
        Some(notice.on_dismiss("dismiss")),
    ))
}

#[test]
fn actionable_snackbar_waits_for_undo_or_explicit_dismissal() {
    use super::input::key;
    use iced::keyboard::key::Named;
    for dismiss in [false, true] {
        let view = || actionable(snackbar("Item deleted").action("Undo", "undo"));
        let mut ui = Harness::configured(
            view(),
            Size::new(320., 160.),
            Theme::light().reduced_motion(true),
        );
        ui.at(0);
        ui.at(5000);
        assert!(ui.messages.is_empty());
        ui.tap_key(key(Named::Tab));
        ui.tap_key(key(Named::Tab));
        if dismiss {
            ui.tap_key(key(Named::Tab));
        }
        ui.rebuild(view());
        ui.at(10_000);
        ui.tap_key(key(Named::Enter));
        ui.at(15_000);
        assert_eq!(ui.messages, [if dismiss { "dismiss" } else { "undo" }]);
    }
}

#[test]
fn explicit_action_timeout_pauses_for_keyboard_focus_and_resumes_remaining_time() {
    use super::input::key;
    use iced::keyboard::{Modifiers, key::Named};
    let duration = std::time::Duration::from_secs(4);
    for notice in [
        snackbar("Saved").duration(duration).action("Undo", "undo"),
        snackbar("Saved").action("Undo", "undo").duration(duration),
    ] {
        let mut ui = Harness::configured(actionable(notice), Size::new(320., 160.), Theme::light());
        ui.at(0);
        ui.at(1000);
        ui.tap_key(key(Named::Tab));
        ui.tap_key(key(Named::Tab));
        ui.at(10_000);
        assert!(ui.messages.is_empty());
        ui.tap_key(key(Named::Tab).modifiers(Modifiers::SHIFT));
        ui.at(12_999);
        assert!(ui.messages.is_empty());
        ui.at(13_000);
        assert_eq!(ui.messages, ["dismiss"]);
    }
}

#[test]
fn cancelled_undo_click_does_not_keep_the_timeout_paused() {
    let notice = snackbar("Saved")
        .action("Undo", "undo")
        .duration(std::time::Duration::from_secs(4));
    let mut ui = Harness::configured(actionable(notice), Size::new(320., 160.), Theme::light());
    ui.at(0);
    let undo = ui.find("Undo").center();
    ui.move_to(undo);
    ui.down();
    ui.at(1000);
    ui.move_to((5., 5.));
    ui.up();
    ui.at(5000);
    assert_eq!(ui.messages, ["dismiss"]);
}

#[test]
#[ignore = "reference suite; run with --ignored"]
fn visual_references_snackbar_keyboard_actions() {
    use super::input::key;
    use iced::keyboard::key::Named;
    for dark in [false, true] {
        let mut ui = Harness::new(
            actionable(snackbar("Workspace duplicated").action("Undo", "undo")),
            Size::new(320., 160.),
            super::theme(dark).reduced_motion(true),
        );
        ui.at(0);
        ui.tap_key(key(Named::Tab));
        ui.tap_key(key(Named::Tab));
        let prefix = super::themed_name("snackbar", dark);
        ui.capture_at(5000, &format!("{prefix}/04-undo-focused"));
        ui.tap_key(key(Named::Tab));
        ui.capture_at(5100, &format!("{prefix}/05-close-focused"));
    }
}

#[test]
fn persistent_action_close_button_dismisses_once_without_clicking_through() {
    let notice = snackbar("Deleted")
        .duration(std::time::Duration::from_secs(1))
        .action("Undo", "undo")
        .persistent()
        .on_dismiss("dismiss");
    let mut ui = Harness::configured(
        snackbar::host(
            crate::button("Background")
                .width(Length::Fill)
                .height(Length::Fill)
                .on_press("background"),
            Some(notice),
        ),
        Size::new(280., 160.),
        Theme::light().reduced_motion(true),
    );
    ui.at(0);
    ui.at(5000);
    assert!(ui.messages.is_empty());
    // The close button sits at the trailing edge, centered alongside Undo.
    let center_y = ui.find("Undo").center_y();
    ui.move_to((280. - 16. - 16. - 20., center_y));
    ui.down();
    ui.up();
    ui.at(6000);
    assert_eq!(ui.messages, ["dismiss"]);
}
