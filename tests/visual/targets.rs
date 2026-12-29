//! Layout, focus, input and paint must all agree on the reserved targets.
use super::{harness::Harness, input::key, theme, themed_name};
use crate::{
    ButtonSize, ButtonVariant, Element, FabSize, TargetSize, Theme, button, button_group, focus,
    icon_button, input_chip,
};
use iced::{
    Event, Length, Point, Rectangle, Size,
    advanced::widget::{Operation, operation::Focusable},
    keyboard::{Modifiers, key::Named},
    mouse, touch, widget, window,
};

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Main,
    Remove,
    Other,
    Height(f32),
    Dismiss,
}

fn targets(ui: &mut Harness<'_, Msg>) -> Vec<Rectangle> {
    #[derive(Default)]
    struct Targets(Vec<Rectangle>);
    impl Operation for Targets {
        fn traverse(&mut self, f: &mut dyn FnMut(&mut dyn Operation)) {
            f(self);
        }
        fn focusable(&mut self, _: Option<&widget::Id>, bounds: Rectangle, _: &mut dyn Focusable) {
            self.0.push(bounds);
        }
    }
    let mut t = Targets::default();
    ui.operate(&mut t);
    t.0
}

fn click(ui: &mut Harness<'_, Msg>, point: (f32, f32)) {
    ui.move_to(point);
    ui.down();
    ui.up();
}

fn icons(policy: TargetSize) -> Element<'static, Msg> {
    let widgets = Theme::light().widgets().target_size(policy);
    widget::row![
        widgets
            .icon_button(super::icon::add())
            .variant(ButtonVariant::Filled)
            .on_press(Msg::Main),
        icon_button(super::icon::add())
            .target_size(policy)
            .variant(ButtonVariant::Tonal)
            .on_press(Msg::Other)
    ]
    .into()
}

#[test]
fn adjacent_targets_reserve_space_and_keep_paint_centered() {
    for (policy, extent) in [
        (TargetSize::Compact, 40.),
        (TargetSize::Pointer, 44.),
        (TargetSize::Touch, 48.),
    ] {
        let mut ui = Harness::configured(icons(policy), Size::new(180., 60.), Theme::light());
        let b = targets(&mut ui);
        assert_eq!(b.len(), 2);
        for (i, r) in b.iter().enumerate() {
            assert_eq!(r.size(), Size::new(extent, extent));
            assert_eq!(r.x, i as f32 * extent);
        }
        let offset = (extent - 40.) as u32;
        let compact = Harness::configured(
            icons(TargetSize::Compact),
            Size::new(180., 60.),
            Theme::light(),
        )
        .frame();
        assert!(ui.frame().crop(offset, offset, 80, 80) == compact.crop(0, 0, 80, 80));
        click(&mut ui, (extent - 0.5, extent - 0.5));
        click(&mut ui, (extent, 0.5));
        click(&mut ui, (2. * extent, 12.));
        click(&mut ui, (2., extent));
        assert_eq!(ui.messages, [Msg::Main, Msg::Other]);
        ui.move_to((extent - 1., 2.));
        ui.down();
        ui.move_to((extent + 1., 2.));
        ui.up();
        assert_eq!(ui.messages.len(), 2);
    }
}

#[test]
fn touch_release_belongs_to_the_pressing_finger_and_lost_touches_cancel() {
    let mut ui = Harness::configured(
        icons(TargetSize::Touch),
        Size::new(170., 64.),
        Theme::light(),
    );
    let id = touch::Finger(1);
    let position = Point::new(47., 47.);
    // iced_winit supplies the finger location as the pointer position.
    ui.move_to(position);
    ui.event(Event::Touch(touch::Event::FingerPressed { id, position }));
    ui.event(Event::Touch(touch::Event::FingerLifted {
        id: touch::Finger(2),
        position,
    }));
    assert!(ui.messages.is_empty());
    ui.event(Event::Touch(touch::Event::FingerLost { id, position }));
    ui.event(Event::Touch(touch::Event::FingerLifted { id, position }));
    assert!(ui.messages.is_empty());
    ui.event(Event::Touch(touch::Event::FingerPressed { id, position }));
    ui.event(Event::Touch(touch::Event::FingerLifted { id, position }));
    ui.up();
    assert_eq!(ui.messages, [Msg::Main]);
}

#[test]
fn target_size_overrides_are_local_and_respect_parent_clipping() {
    let widgets = Theme::light().widgets().target_size(TargetSize::Touch);
    let controls = widget::column![
        widgets
            .button("Save")
            .target_size(TargetSize::Compact)
            .on_press(Msg::Main),
        widgets
            .button("XS")
            .size(ButtonSize::ExtraSmall)
            .on_press(Msg::Main),
        widgets
            .button("Large")
            .size(ButtonSize::Large)
            .on_press(Msg::Main),
        widgets.assist_chip("Share").on_press(Msg::Main),
        widgets.chip("Tag", true).on_press(Msg::Main),
        widgets
            .fab(widget::space())
            .size(FabSize::Small)
            .on_press(Msg::Main),
        widgets
            .icon_button(widget::space())
            .disabled(true)
            .on_press(Msg::Other),
    ];
    let mut ui = Harness::configured(controls, Size::new(400., 500.), Theme::light());
    let b = targets(&mut ui);
    assert_eq!(
        b.iter().map(|r| r.height).collect::<Vec<_>>(),
        [40., 48., 96., 48., 48., 48.]
    );
    click(&mut ui, (4., 333.));
    assert!(ui.messages.is_empty());
    ui.rebuild(
        widget::scrollable(widget::column![
            icons(TargetSize::Touch),
            widget::space().height(120)
        ])
        .width(150)
        .height(35),
    );
    click(&mut ui, (1., 34.));
    click(&mut ui, (1., 36.));
    assert_eq!(ui.messages, [Msg::Main]);
    ui.rebuild(icons(TargetSize::Touch));
    ui.resize(Size::new(65., 26.));
    let b = targets(&mut ui);
    assert_eq!(b[0].size(), Size::new(48., 26.));
    assert_eq!(b[1].size(), Size::new(17., 26.));
}

#[test]
fn mixed_shrink_group_cannot_spend_the_entire_row_on_one_target() {
    let group = button_group([
        icon_button(widget::space()).on_press(Msg::Main),
        icon_button(widget::space())
            .target_size(TargetSize::Touch)
            .on_press(Msg::Other),
    ])
    .width(Length::Shrink);
    // 12px gap leaves exactly 48px for both buttons.
    let mut ui = Harness::configured(group, Size::new(60., 48.), Theme::light());
    let b = targets(&mut ui);
    assert!(
        b.iter().all(|r| r.width > 0. && r.x + r.width <= 60.01),
        "{b:?}"
    );
    for r in b {
        click(&mut ui, (r.center_x(), r.center_y()));
    }
    assert_eq!(ui.messages, [Msg::Main, Msg::Other]);
}

#[test]
fn group_press_and_constrained_shrink_keep_minimum_targets_when_they_fit() {
    for width in [Length::Fill, Length::Shrink] {
        let group = button_group([
            button("Share")
                .on_press(Msg::Main)
                .target_size(TargetSize::Touch),
            icon_button(widget::space())
                .target_size(TargetSize::Touch)
                .on_press(Msg::Other),
        ])
        .width(width);
        let mut ui = Harness::configured(group, Size::new(120., 90.), Theme::light().expressive());
        ui.frame();
        ui.move_to((8., 5.));
        ui.down();
        for t in [0, 40, 140, 800] {
            ui.at(t);
            let b = targets(&mut ui);
            assert!(b.iter().all(|r| r.width >= 48. && r.height >= 48.), "{b:?}");
            assert!(b[0].x + b[0].width <= b[1].x && b[1].x + b[1].width <= 120.01);
        }
        ui.up();
        assert_eq!(ui.messages, [Msg::Main]);
    }
}

fn chip(width: Length, disabled: bool) -> Element<'static, Msg> {
    focus::scope(
        input_chip("A")
            .target_size(TargetSize::Touch)
            .width(width)
            .on_press(Msg::Main)
            .on_remove(Msg::Remove)
            .disabled(disabled),
    )
}

#[test]
fn removable_chip_reserves_two_independent_targets_and_focus_stops() {
    for width in [Length::Shrink, Length::Fixed(144.), Length::Fill] {
        let mut ui = Harness::configured(chip(width, false), Size::new(240., 80.), Theme::light());
        let b = targets(&mut ui);
        assert_eq!(b.len(), 2);
        assert!(b[0].width >= 48., "{b:?}");
        assert_eq!(b[0].height, 48.);
        assert_eq!(b[1].size(), Size::new(48., 48.));
        assert_eq!(b[0].x + b[0].width, b[1].x, "{b:?}");
        click(&mut ui, (b[1].x - 1., 1.));
        click(&mut ui, (b[1].x, 1.));
        click(&mut ui, (b[1].x + 47., 47.));
        ui.move_to((1., 1.));
        ui.down();
        ui.move_to(b[1].center());
        ui.up();
        ui.down();
        ui.move_to((1., 1.));
        ui.up();
        assert_eq!(ui.messages, [Msg::Main, Msg::Remove, Msg::Remove]);
        ui.rebuild(chip(width, true));
        assert!(targets(&mut ui).is_empty());
        click(&mut ui, (b[1].x + 24., 24.));
        ui.rebuild(chip(width, false));
        for named in [Named::Tab, Named::Space, Named::Tab, Named::Enter] {
            ui.tap_key(key(named));
        }
        assert_eq!(&ui.messages[3..], [Msg::Main, Msg::Remove]);
    }
}

#[test]
fn narrow_removable_chips_keep_both_actions_reachable_at_large_text_sizes() {
    let mut theme = Theme::light();
    theme.typography = theme.typography.scaled(2.0);
    let widgets = theme.widgets().target_size(TargetSize::Touch);
    for width in [64., 96., 184.] {
        let mut ui = Harness::configured(
            widgets
                .input_chip("Long label in a small space")
                .width(Length::Fill)
                .on_press(Msg::Main)
                .on_remove(Msg::Remove),
            Size::new(width, 100.),
            theme.clone(),
        );
        let b = targets(&mut ui);
        let split = width - (width / 2.).min(48.);
        assert_eq!(b[0].width, split);
        assert_eq!(b[1].x, split);
        assert_eq!(b[1].width, width - split);
        assert_eq!(b[0].height, b[1].height);
        assert!(b[0].height > 48.);
        ui.frame();
        click(&mut ui, (split - 0.5, 1.));
        click(&mut ui, (split, b[1].height - 1.));
        assert_eq!(ui.messages, [Msg::Main, Msg::Remove]);
    }
}

#[test]
fn dropping_a_chip_callback_cancels_its_press_and_preserves_removal() {
    for size in [TargetSize::Compact, TargetSize::Touch] {
        let chip = || input_chip("Name").target_size(size).on_remove(Msg::Remove);
        let mut ui = Harness::configured(
            chip().on_press(Msg::Main),
            Size::new(240., 80.),
            Theme::light(),
        );
        ui.move_to((8., 12.));
        ui.down();
        ui.rebuild(chip());
        ui.up();
        assert!(ui.messages.is_empty());
        let b = targets(&mut ui);
        assert_eq!(b.len(), 1);
        ui.move_to(b[0].center());
        ui.down();
        ui.up();
        assert_eq!(ui.messages, [Msg::Remove]);
    }
}

fn sheet(
    modal: bool,
    height: f32,
    open: bool,
    detached: bool,
    snaps: &[f32],
) -> Element<'static, Msg> {
    let sheet = crate::bottom_sheet(button("Sheet action").on_press(Msg::Main))
        .height(height)
        .open(open)
        .detached(detached)
        .on_height(Msg::Height)
        .snap_points(snaps.iter().copied())
        .on_dismiss(Msg::Dismiss);
    focus::scope(crate::sheet::host(
        widget::container(button("Background").on_press(Msg::Other)).padding(24),
        if modal { sheet } else { sheet.standard() },
    ))
}

fn opened(modal: bool, detached: bool) -> Harness<'static, Msg> {
    let mut ui = Harness::configured(
        sheet(
            modal,
            200.,
            true,
            detached,
            &[400., 200., f32::NAN, 200., 10.],
        ),
        Size::new(480., 600.),
        Theme::light(),
    );
    ui.at(0);
    ui.frame();
    ui.at(400);
    ui.frame();
    ui
}

#[test]
fn changing_sheet_mode_cancels_a_pending_handle_press() {
    for modal in [true, false] {
        let mut ui = opened(modal, false);
        ui.move_to((240., 418.));
        ui.down();
        ui.rebuild(sheet(!modal, 200., true, false, &[200., 400.]));
        ui.up();
        assert!(ui.messages.is_empty());
        click(&mut ui, (240., 418.));
        assert_eq!(ui.messages, [Msg::Height(400.)]);
    }
}

#[test]
fn toggling_the_handle_keeps_the_body_scrolled() {
    let view = |resize| {
        let panel = crate::bottom_sheet(widget::column![
            widget::space().height(800),
            button("End of sheet").on_press(Msg::Main)
        ])
        .height(200.)
        .open(true);
        crate::sheet::host(
            widget::space(),
            if resize {
                panel.on_height(Msg::Height)
            } else {
                panel
            },
        )
    };
    let mut ui = Harness::configured(view(true), Size::new(480., 600.), Theme::light());
    ui.at(0);
    ui.frame();
    ui.at(400);
    ui.move_to((180., 510.));
    ui.event(Event::Mouse(mouse::Event::WheelScrolled {
        delta: mouse::ScrollDelta::Lines { x: 0., y: -100. },
    }));
    for resize in [true, false, true] {
        ui.rebuild(view(resize));
        ui.click("End of sheet");
    }
    assert_eq!(ui.messages, [Msg::Main, Msg::Main, Msg::Main]);
}

#[test]
fn handle_drag_uses_the_visible_height_limit_and_can_dismiss() {
    let mut ui = opened(true, true);
    ui.move_to((240., 400.));
    ui.down();
    ui.move_to((240., 1.));
    ui.up();
    assert_eq!(ui.messages, [Msg::Height(528.), Msg::Height(400.)]);
    ui.move_to((240., 400.));
    ui.down();
    ui.move_to((240., 560.));
    ui.up();
    assert_eq!(&ui.messages[2..], [Msg::Height(56.), Msg::Dismiss]);
}

#[test]
fn handle_is_a_48px_target_above_scroll_content_and_cycles_without_dragging() {
    for modal in [false, true] {
        let mut ui = opened(modal, false);
        let b = targets(&mut ui);
        let handle = b[b.len() - 2];
        assert_eq!(
            handle,
            Rectangle::new(Point::new(0., 400.), Size::new(480., 48.))
        );
        assert_eq!(b.last().unwrap().y, 448.);
        click(&mut ui, (440., 447.5));
        assert_eq!(ui.messages, [Msg::Height(400.)]);
        ui.rebuild(sheet(modal, 400., true, false, &[400., 200., 200.]));
        ui.move_to((32., 210.));
        ui.down();
        ui.move_to((31., 212.));
        ui.up();
        click(&mut ui, (35., 249.));
        assert_eq!(
            ui.messages,
            [Msg::Height(400.), Msg::Height(200.), Msg::Main]
        );
    }
}

#[test]
fn handle_keyboard_activation_needs_a_matching_release_and_preserves_modal_tab_order() {
    for modal in [true, false] {
        let mut ui = opened(modal, false);
        if !modal {
            ui.tap_key(key(Named::Tab));
            ui.tap_key(key(Named::Tab));
        }
        ui.event(key(Named::Enter).release());
        ui.event(key(Named::Space).press());
        ui.tap_key(key(Named::Tab));
        ui.event(key(Named::Space).release());
        assert!(ui.messages.is_empty());
        ui.tap_key(key(Named::Enter));
        ui.tap_key(key(Named::Tab).modifiers(Modifiers::SHIFT));
        ui.tap_key(key(Named::Space));
        assert_eq!(ui.messages, [Msg::Main, Msg::Height(400.)]);
        ui.rebuild(sheet(modal, 400., true, false, &[200., 400.]));
        ui.tap_key(key(Named::Enter));
        assert_eq!(ui.messages.last(), Some(&Msg::Height(200.)));
        ui.event(key(Named::Enter).press());
        ui.event(Event::Window(window::Event::Unfocused));
        ui.event(Event::Window(window::Event::Focused));
        ui.event(key(Named::Enter).release());
        assert_eq!(ui.messages.len(), 3);
        ui.event(key(Named::Enter).press());
        ui.rebuild(sheet(modal, 400., false, false, &[200., 400.]));
        ui.at(500);
        ui.event(key(Named::Enter).release());
        assert_eq!(ui.messages.len(), 3);
    }
}

#[test]
fn detached_sheet_bounds_snap_limits_and_non_drag_activation_agree() {
    let mut ui = opened(true, true);
    assert_eq!(
        targets(&mut ui)[0],
        Rectangle::new(Point::new(16., 384.), Size::new(448., 48.))
    );
    ui.rebuild(sheet(true, 200., true, true, &[200., 800., 900.]));
    click(&mut ui, (240., 399.));
    assert_eq!(ui.messages, [Msg::Height(528.)]);
    ui.rebuild(sheet(true, 528., true, true, &[200., 800., 900.]));
    click(&mut ui, (240., 90.));
    assert_eq!(ui.messages.last(), Some(&Msg::Height(200.)));
    ui.rebuild(sheet(true, 264., true, true, &[]));
    click(&mut ui, (240., 358.));
    assert_eq!(ui.messages.last(), Some(&Msg::Height(528.)));
    click(&mut ui, (240., 592.));
    assert_eq!(ui.messages.last(), Some(&Msg::Dismiss));
    ui.resize(Size::new(25., 30.));
    ui.frame();
    assert!(targets(&mut ui)[0].height <= 30.);
}

#[test]
fn modal_scrim_dismissal_needs_a_matching_outside_tap() {
    let mut ui = opened(true, true);
    let inside = Point::new(241., 399.);
    let outside = Point::new(241., 596.);
    let down = |n, position| {
        Event::Touch(touch::Event::FingerPressed {
            id: touch::Finger(n),
            position,
        })
    };
    let up = |n, position| {
        Event::Touch(touch::Event::FingerLifted {
            id: touch::Finger(n),
            position,
        })
    };
    ui.event(down(1, inside));
    ui.event(down(2, outside));
    ui.event(up(2, outside));
    ui.event(up(1, inside));
    assert_eq!(ui.messages, [Msg::Height(400.)]);
    ui.event(down(1, outside));
    ui.event(up(2, outside));
    ui.event(up(1, inside));
    ui.event(down(1, outside));
    ui.event(Event::Touch(touch::Event::FingerLost {
        id: touch::Finger(1),
        position: outside,
    }));
    ui.event(up(1, outside));
    assert_eq!(ui.messages.len(), 1);
    ui.event(down(1, outside));
    ui.event(up(1, outside));
    assert_eq!(ui.messages, [Msg::Height(400.), Msg::Dismiss]);
}

#[test]
fn handle_drag_tracks_one_finger_and_cancels_without_cycling() {
    let mut ui = opened(true, false);
    let id = touch::Finger(1);
    let position = Point::new(240., 420.);
    ui.event(Event::Touch(touch::Event::FingerPressed { id, position }));
    ui.event(Event::Touch(touch::Event::FingerMoved {
        id,
        position: Point::new(240., 250.),
    }));
    ui.event(Event::Touch(touch::Event::FingerLost {
        id: touch::Finger(2),
        position,
    }));
    ui.event(Event::Touch(touch::Event::FingerLost { id, position }));
    ui.event(Event::Touch(touch::Event::FingerLifted { id, position }));
    assert_eq!(ui.messages, [Msg::Height(370.), Msg::Height(200.)]);
    ui.event(Event::Touch(touch::Event::FingerPressed { id, position }));
    ui.event(Event::Touch(touch::Event::FingerLifted { id, position }));
    assert_eq!(ui.messages.last(), Some(&Msg::Height(400.)));
}

#[test]
#[ignore = "reference suite; run with --ignored"]
fn visual_references_target_sizes_and_sheet_handle() {
    for dark in [false, true] {
        let rows = widget::Column::with_children(
            [TargetSize::Compact, TargetSize::Pointer, TargetSize::Touch]
                .into_iter()
                .map(|size| {
                    let w = theme(dark).widgets().target_size(size);
                    widget::row![
                        icons(size),
                        w.input_chip("Studio")
                            .on_press(Msg::Main)
                            .on_remove(Msg::Remove),
                        w.button("Save").on_press(Msg::Other)
                    ]
                    .spacing(12)
                    .align_y(iced::Alignment::Center)
                    .into()
                }),
        )
        .spacing(12);
        let mut ui = Harness::new(
            focus::scope(widget::container(rows).padding(16)),
            Size::new(408., 202.),
            theme(dark),
        );
        ui.capture(&themed_name("targets/actions", dark));
        for _ in 0..14 {
            ui.tap_key(key(Named::Tab));
        }
        ui.at(200);
        ui.capture(&themed_name("targets/remove-focus", dark));
        let mut ui = Harness::new(
            sheet(true, 180., true, true, &[180., 240.]),
            Size::new(408., 340.),
            theme(dark),
        );
        ui.at(0);
        ui.frame();
        ui.capture_at(400, &themed_name("targets/handle-focus", dark));
        ui.move_to((245., 180.));
        ui.down();
        ui.capture_at(450, &themed_name("targets/handle-held", dark));
    }
}
