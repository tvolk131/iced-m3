//! Geometry, retained focus, dismissal and adaptive action composition.
use super::{harness::Harness, icon, input::key, reference::Image, theme, themed_name};
use crate::{
    ButtonSize, ButtonVariant, Element, FabColor, FabMenu, FabMenuItem, FabSize, MenuItem, Recipe,
    SplitButton, TargetSize, Theme, ToolbarAction, action_toolbar, button, extended_fab, fab,
    focus,
};
use iced::{
    Event, Length, Rectangle, Size,
    advanced::widget::{Operation, operation::Focusable},
    keyboard::{Modifiers, key::Named},
    widget, window,
};

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Toggle,
    Action(usize),
    Other,
}

fn ui(content: impl Into<Element<'static, Msg>>, width: f32, height: f32) -> Harness<'static, Msg> {
    let mut ui = Harness::new(
        focus::scope(content),
        Size::new(width, height),
        Theme::light().reduced_motion(true),
    );
    ui.at(0);
    ui.frame();
    ui
}

fn targets(ui: &mut Harness<'_, Msg>) -> Vec<Rectangle> {
    #[derive(Default)]
    struct Targets(Vec<Rectangle>);
    impl Operation for Targets {
        fn traverse(&mut self, f: &mut dyn FnMut(&mut dyn Operation)) {
            f(self);
        }
        fn focusable(&mut self, _: Option<&widget::Id>, r: Rectangle, _: &mut dyn Focusable) {
            self.0.push(r)
        }
    }
    let mut op = Targets::default();
    ui.operate(&mut op);
    op.0
}
fn pixel(img: &Image, x: u32, y: u32) -> [u8; 4] {
    let i = (2 * y * img.width + x * 2) as usize * 4;
    img.pixels[i..i + 4].try_into().unwrap()
}
fn tap(ui: &mut Harness<'_, Msg>, key_name: Named) {
    ui.tap_key(key(key_name));
}

const SIZES: [FabSize; 3] = [FabSize::Regular, FabSize::Medium, FabSize::Large];
const SPLITS: [ButtonSize; 5] = [
    ButtonSize::ExtraSmall,
    ButtonSize::Small,
    ButtonSize::Medium,
    ButtonSize::Large,
    ButtonSize::ExtraLarge,
];
fn extended(size: FabSize, show: bool) -> crate::Fab<'static, Msg> {
    extended_fab(icon::add().size(size.icon_size()), "Create")
        .recipe(Recipe::Expressive)
        .size(size)
        .extended(show)
        .on_press(Msg::Action(0))
}
#[test]
fn fab_families_coordinate_artwork_height_padding_and_collapse() {
    for (size, height, art, inset, gap) in [
        (FabSize::Regular, 56., 24., 16., 8.),
        (FabSize::Medium, 80., 28., 26., 12.),
        (FabSize::Large, 96., 36., 28., 16.),
    ] {
        assert_eq!((size.dimension(), size.icon_size()), (height, art));
        let square = || {
            fab(icon::add().size(art))
                .size(size)
                .on_press(Msg::Action(0))
        };
        let mut regular = ui(square(), 380., 156.);
        let mut labeled = ui(extended(size, true), 380., 156.);
        let mut collapsed = ui(extended(size, false), 380., 156.);
        assert_eq!(targets(&mut regular)[0].size(), Size::new(height, height));
        assert_eq!(targets(&mut collapsed), targets(&mut regular));
        assert!(collapsed.frame() == regular.frame());
        let label = labeled.find("Create");
        let target = targets(&mut labeled)[0];
        assert_eq!(target.height, height);
        assert_eq!(label.x, inset + art + gap);
        assert_eq!(target.width - label.width, 2. * inset + art + gap);
        assert_eq!(label.center_y(), height / 2.);
    }
    let mut original = ui(
        extended_fab(icon::add(), "Create")
            .size(FabSize::Large)
            .on_press(Msg::Other),
        310.,
        156.,
    );
    assert_eq!(targets(&mut original)[0].height, 56.);
    assert_eq!(original.find("Create").x, 52.);
    let mut small = ui(
        fab(icon::add()).size(FabSize::Small).on_press(Msg::Other),
        160.,
        90.,
    );
    assert_eq!(targets(&mut small)[0].height, 40.);
}

#[test]
fn accent_and_container_fills_use_their_own_foreground_roles() {
    for dark in [false, true] {
        let t = theme(dark);
        let c = t.colors;
        for (family, container, on_container, accent, on_accent) in [
            (
                FabColor::Primary,
                c.primary_container,
                c.on_primary_container,
                c.primary,
                c.on_primary,
            ),
            (
                FabColor::Secondary,
                c.secondary_container,
                c.on_secondary_container,
                c.secondary,
                c.on_secondary,
            ),
            (
                FabColor::Tertiary,
                c.tertiary_container,
                c.on_tertiary_container,
                c.tertiary,
                c.on_tertiary,
            ),
        ] {
            for (strong, fill, ink) in [(false, container, on_container), (true, accent, on_accent)]
            {
                let mut ui = Harness::new(
                    fab(icon::add())
                        .color(family)
                        .accent(strong)
                        .on_press(Msg::Toggle),
                    Size::new(100., 80.),
                    t.clone(),
                );
                let img = ui.frame();
                assert_eq!(pixel(&img, 12, 28), fill.into_rgba8());
                assert_eq!(pixel(&img, 28, 28), ink.into_rgba8());
            }
        }
    }
}

#[test]
fn interrupted_fab_collapse_keeps_focus_and_settles_under_reduced_motion() {
    let make = |show| focus::scope(extended(FabSize::Large, show));
    let mut ui = Harness::new(
        make(true),
        Size::new(340., 140.),
        Theme::light().expressive(),
    );
    ui.at(0);
    ui.frame();
    tap(&mut ui, Named::Tab);
    let before = targets(&mut ui)[0];
    ui.rebuild(make(false));
    ui.at(10);
    ui.at(75);
    let middle = targets(&mut ui)[0];
    assert!(middle.width < before.width && middle.width > 96.);
    ui.rebuild(make(true));
    ui.at(76);
    ui.at(120);
    ui.set_theme(Theme::light().reduced_motion(true));
    ui.frame();
    ui.at(125);
    assert_eq!(targets(&mut ui)[0], before);
    assert_eq!(ui.at(130), window::RedrawRequest::Wait);
    tap(&mut ui, Named::Enter);
    assert_eq!(ui.messages, [Msg::Action(0)]);
}

fn split() -> SplitButton<'static, Msg> {
    SplitButton::new(
        "Save",
        Msg::Action(0),
        [
            MenuItem::new("Save copy", Msg::Action(1)),
            MenuItem::new("Archive", Msg::Action(2)).disabled(true),
            MenuItem::new("Export", Msg::Action(3)),
        ],
    )
}

#[test]
fn split_sizes_reserve_touch_targets_and_preserve_the_inter_button_gap() {
    for (size, w, pad) in SPLITS
        .into_iter()
        .zip([48., 48., 56., 96., 136.])
        .zip([12., 16., 24., 48., 64.])
        .map(|((s, w), p)| (s, w, p))
    {
        let mut ui = ui(split().size(size), 560., 340.);
        let b = targets(&mut ui);
        assert_eq!(b.len(), 2);
        assert_eq!(b[1].size(), Size::new(w, size.height().max(48.)));
        assert_eq!(b[0].height, b[1].height);
        assert!(b[0].width >= 48.);
        assert_eq!(b[1].x, b[0].width + 2.);
        assert_eq!(ui.find("Save").x, pad);
        ui.move_to((b[0].width + 1., 15.));
        ui.down();
        ui.up();
        assert!(ui.messages.is_empty());
        ui.click("Save");
        assert_eq!(ui.messages, [Msg::Action(0)]);
    }
    let mut compact = ui(
        split()
            .size(ButtonSize::ExtraSmall)
            .target_size(TargetSize::Compact),
        300.,
        160.,
    );
    assert_eq!(targets(&mut compact)[1].height, 32.);
}

#[test]
fn split_menu_gap_is_measured_from_the_visible_button() {
    for size in [
        ButtonSize::ExtraSmall,
        ButtonSize::Small,
        ButtonSize::Medium,
    ] {
        for target in [TargetSize::Compact, TargetSize::Pointer, TargetSize::Touch] {
            let mut ui = ui(split().size(size).target_size(target), 320., 340.);
            let arrow = targets(&mut ui)[1];
            ui.move_to(arrow.center());
            ui.down();
            ui.up();
            ui.at(250);
            // The first label follows 8px of menu and 12px of item padding.
            let menu_top = ui.find("Save copy").y - 8. - 12.;
            assert_eq!(menu_top - (arrow.center_y() + size.height() / 2.), 4.);
        }
    }
}

#[test]
fn split_menu_and_primary_are_independent_and_restore_keyboard_focus() {
    let mut ui = ui(split(), 340., 320.);
    tap(&mut ui, Named::Tab);
    tap(&mut ui, Named::Enter);
    tap(&mut ui, Named::Tab);
    tap(&mut ui, Named::Space);
    ui.at(150);
    tap(&mut ui, Named::ArrowDown);
    tap(&mut ui, Named::Enter);
    assert_eq!(ui.messages, [Msg::Action(0), Msg::Action(3)]);
    ui.at(300);
    tap(&mut ui, Named::Enter);
    ui.at(350);
    tap(&mut ui, Named::Escape);
    ui.at(500);
    ui.tap_key(key(Named::Tab).modifiers(Modifiers::SHIFT));
    tap(&mut ui, Named::Space);
    assert_eq!(ui.messages.last(), Some(&Msg::Action(0)));
    ui.rebuild(focus::scope(split().action_disabled(true)));
    assert_eq!(targets(&mut ui).len(), 1);
    tap(&mut ui, Named::Tab);
    tap(&mut ui, Named::Enter);
    ui.at(600);
    ui.click("Save copy");
    assert_eq!(ui.messages.last(), Some(&Msg::Action(1)));
}

#[test]
fn disabling_a_split_menu_cancels_pending_choice_and_keeps_the_primary() {
    let mut ui = ui(split(), 340., 320.);
    tap(&mut ui, Named::Tab);
    tap(&mut ui, Named::Tab);
    tap(&mut ui, Named::ArrowDown);
    ui.at(50);
    ui.event(key(Named::Enter).press());
    ui.rebuild(focus::scope(split().menu_disabled(true)));
    ui.event(key(Named::Enter).release());
    assert!(ui.messages.is_empty());
    assert_eq!(targets(&mut ui).len(), 1);
    ui.click("Save");
    assert_eq!(ui.messages, [Msg::Action(0)]);
    ui.rebuild(focus::scope(
        SplitButton::new("Save", Msg::Action(0), []).action_disabled(true),
    ));
    assert!(targets(&mut ui).is_empty());
}

fn actions(open: bool, cap: f32) -> FabMenu<'static, Msg> {
    FabMenu::new(
        icon::add(),
        open,
        Msg::Toggle,
        ["Document", "Project", "Folder", "Photo", "Scan", "Link"]
            .into_iter()
            .enumerate()
            .map(|(i, label)| FabMenuItem::new(label, icon::Icon, Msg::Action(i)).disabled(i == 1)),
    )
    .color(FabColor::Tertiary)
    .max_height(cap)
}
fn anchored(open: bool, cap: f32) -> Element<'static, Msg> {
    focus::scope(
        widget::container(actions(open, cap))
            .align_right(Length::Fill)
            .align_bottom(Length::Fill)
            .padding(12),
    )
}
#[test]
fn fab_menu_keeps_close_pinned_and_tabs_from_close_through_scrolled_choices() {
    let mut ui = Harness::new(
        anchored(false, 200.),
        Size::new(320., 280.),
        Theme::light().reduced_motion(true),
    );
    ui.at(0);
    ui.frame();
    tap(&mut ui, Named::Tab);
    tap(&mut ui, Named::Enter);
    assert_eq!(ui.messages, [Msg::Toggle]);
    let close = targets(&mut ui)[0];
    ui.rebuild(anchored(true, 200.));
    ui.at(10);
    ui.at(60);
    let bounds = targets(&mut ui);
    assert_eq!(bounds.len(), 6);
    assert_eq!(bounds[0], close);
    assert_eq!(bounds[0].size(), Size::new(56., 56.));
    assert!(bounds[1].y >= 68.);
    for index in [0, 2, 3, 4, 5] {
        tap(&mut ui, Named::Tab);
        ui.at(80 + index as u64 * 10);
        tap(&mut ui, Named::Enter);
        assert_eq!(ui.messages.last(), Some(&Msg::Action(index)));
    }
    assert!(ui.find("Link").center_y() < close.y);
    assert_eq!(targets(&mut ui)[0], close);
    tap(&mut ui, Named::Escape);
    assert_eq!(ui.messages.last(), Some(&Msg::Toggle));
    ui.rebuild(anchored(false, 200.));
    ui.at(200);
    assert_eq!(targets(&mut ui), [close]);
    tap(&mut ui, Named::Space);
    assert_eq!(ui.messages.iter().filter(|m| m == &&Msg::Toggle).count(), 3);
}

#[test]
fn reopening_a_fab_menu_leaves_focus_on_an_outside_action() {
    let view = |open| {
        focus::scope(widget::column![
            actions(open, 180.),
            button("Next").on_press(Msg::Other)
        ])
    };
    let mut ui = Harness::new(
        view(true),
        Size::new(320., 280.),
        Theme::light().reduced_motion(true),
    );
    ui.at(0);
    ui.frame();
    tap(&mut ui, Named::Tab);
    tap(&mut ui, Named::Tab);
    tap(&mut ui, Named::Enter);
    assert_eq!(ui.messages, [Msg::Action(0)]);
    ui.rebuild(view(false));
    ui.at(50);
    tap(&mut ui, Named::Tab);
    ui.rebuild(view(true));
    ui.at(100);
    tap(&mut ui, Named::Enter);
    assert_eq!(ui.messages, [Msg::Action(0), Msg::Other]);
}

#[test]
fn closing_menu_cancels_a_held_action_and_arrow_navigation_reveals_last() {
    let mut ui = Harness::new(anchored(true, 170.), Size::new(320., 240.), Theme::light());
    ui.at(0);
    ui.frame();
    let first = ui.find("Document");
    ui.move_to(first.center());
    ui.down();
    ui.rebuild(anchored(false, 170.));
    ui.at(10);
    ui.up();
    ui.rebuild(anchored(true, 170.));
    ui.at(20);
    ui.at(500);
    assert!(ui.messages.is_empty());
    tap(&mut ui, Named::ArrowUp);
    ui.at(550);
    ui.click("Link");
    assert_eq!(ui.messages, [Msg::Action(5)]);
}
fn bar(vertical: bool, floating: bool) -> crate::Toolbar<'static, Msg> {
    action_toolbar(
        ["Add", "Pin", "Share", "Archive", "Delete"]
            .into_iter()
            .enumerate()
            .map(|(i, label)| {
                ToolbarAction::new(label, icon::add(), Msg::Action(i))
                    .disabled(i == 2)
                    .selected(i == 1)
            }),
    )
    .vertical(vertical)
    .floating(floating)
}

#[test]
fn compact_toolbar_moves_only_trailing_actions_into_a_keyboard_menu() {
    for vertical in [false, true] {
        let mut ui = ui(
            bar(vertical, true),
            if vertical { 320. } else { 168. },
            if vertical { 168. } else { 320. },
        );
        let b = targets(&mut ui);
        assert_eq!(b.len(), 3, "{b:?}");
        assert!(b.iter().all(|r| r.size() == Size::new(48., 48.)));
        tap(&mut ui, Named::Tab);
        tap(&mut ui, Named::End);
        tap(&mut ui, Named::Enter);
        ui.at(180);
        tap(&mut ui, Named::Enter);
        assert_eq!(ui.messages, [Msg::Action(3)]);
        ui.at(250);
        tap(&mut ui, Named::Home);
        tap(&mut ui, Named::Space);
        assert_eq!(ui.messages.last(), Some(&Msg::Action(0)));
    }
}

#[test]
fn toolbar_handles_single_slot_and_recovers_after_resizing_while_focused() {
    let mut ui = ui(bar(false, false), 520., 340.);
    assert_eq!(targets(&mut ui).len(), 4);
    tap(&mut ui, Named::Tab);
    tap(&mut ui, Named::End);
    ui.resize(Size::new(80., 340.));
    assert_eq!(targets(&mut ui).len(), 1);
    tap(&mut ui, Named::Enter);
    ui.at(200);
    tap(&mut ui, Named::End);
    tap(&mut ui, Named::Enter);
    assert_eq!(ui.messages, [Msg::Action(4)]);
    ui.resize(Size::new(520., 340.));
    ui.at(450);
    assert_eq!(targets(&mut ui).len(), 4);
    tap(&mut ui, Named::Home);
    tap(&mut ui, Named::Enter);
    assert_eq!(ui.messages.last(), Some(&Msg::Action(0)));
}

#[test]
fn toolbar_resize_cancels_a_disappearing_target_and_tab_exits_the_group() {
    let view = || widget::column![bar(false, true), button("Next").on_press(Msg::Other)];
    let mut ui = ui(view(), 400., 240.);
    let last = targets(&mut ui)[3];
    ui.move_to(last.center());
    ui.down();
    ui.resize(Size::new(168., 240.));
    ui.up();
    assert!(ui.messages.is_empty());
    tap(&mut ui, Named::Tab);
    tap(&mut ui, Named::Tab);
    tap(&mut ui, Named::Enter);
    assert_eq!(ui.messages, [Msg::Other]);
}

#[test]
fn narrow_split_keeps_the_trailing_action_and_clips_the_label() {
    for width in [100., 140., 176.] {
        let mut ui = ui(
            SplitButton::new(
                "Confirm changes to this document",
                Msg::Action(0),
                [MenuItem::new("Copy", Msg::Other)],
            ),
            width,
            200.,
        );
        let b = targets(&mut ui);
        assert_eq!(b.len(), 2);
        assert_eq!(b[1].width, 48.);
        assert_eq!(b[1].x + b[1].width, width);
        ui.move_to(b[1].center());
        ui.down();
        ui.up();
        ui.at(200);
        ui.click("Copy");
        assert_eq!(ui.messages, [Msg::Other]);
    }
}

#[test]
fn opening_and_closing_split_uses_standard_arrow_motion_and_keeps_its_color() {
    let arrow = |t: Theme| {
        let mut ui = Harness::new(
            focus::scope(split().size(ButtonSize::Medium)),
            Size::new(320., 300.),
            t,
        );
        let b = targets(&mut ui)[1];
        let crop = |img: Image| img.crop((b.center_x() as u32 - 12) * 2, 32, 48, 48);
        ui.at(0);
        let down = crop(ui.frame());
        tap(&mut ui, Named::Tab);
        tap(&mut ui, Named::Tab);
        tap(&mut ui, Named::ArrowDown);
        ui.at(1);
        ui.at(36);
        let turning = crop(ui.frame());
        ui.at(900);
        let open = ui.frame();
        let up = crop(open);
        // Verify that the light chevron is still inside the colored button,
        // including during the rotation and at its endpoint.
        for image in [&down, &turning, &up] {
            assert!(
                image
                    .pixels
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .filter(|p| p[0] > 235 && p[1] > 235 && p[2] > 235)
                    .count()
                    > 40
            );
        }
        assert!(down != turning && turning != up && down != up);
        tap(&mut ui, Named::Escape);
        ui.at(910);
        ui.at(1710);
        let closed = crop(ui.frame());
        assert!(closed != up);
        assert_eq!(ui.at(1850), window::RedrawRequest::Wait);
        (turning, up, closed)
    };
    let base = arrow(Theme::light());
    let expressive = arrow(Theme::light().expressive());
    assert!(base == expressive);
}

#[test]
fn disabled_toolbar_actions_are_skipped_in_the_overflow_and_exit_restores_the_trigger() {
    let mut ui = ui(bar(false, true), 168., 300.);
    let b = targets(&mut ui);
    ui.move_to(b[2].center());
    ui.down();
    ui.up();
    ui.at(200);
    ui.click("Share");
    assert!(ui.messages.is_empty());
    ui.click("Delete");
    assert_eq!(ui.messages, [Msg::Action(4)]);
    ui.at(350);
    tap(&mut ui, Named::ArrowLeft);
    tap(&mut ui, Named::Enter);
    assert_eq!(ui.messages.last(), Some(&Msg::Action(1)));
}

#[test]
fn resize_closes_an_obsolete_overflow_menu_and_cancels_its_pressed_row() {
    let mut ui = ui(bar(false, true), 168., 300.);
    tap(&mut ui, Named::Tab);
    tap(&mut ui, Named::End);
    tap(&mut ui, Named::Space);
    ui.at(50);
    let point = ui.find("Archive").center();
    ui.move_to(point);
    ui.down();
    ui.resize(Size::new(480., 300.));
    ui.up();
    assert!(ui.messages.is_empty());
    assert_eq!(targets(&mut ui).len(), 4);
    tap(&mut ui, Named::End);
    tap(&mut ui, Named::Enter);
    assert_eq!(ui.messages, [Msg::Action(4)]);
}

#[test]
fn wheel_scrolling_menu_preserves_the_close_target_and_visible_action() {
    let mut ui = Harness::new(anchored(true, 184.), Size::new(360., 280.), Theme::light());
    ui.at(0);
    ui.frame();
    let close = targets(&mut ui)[0];
    let p = ui.find("Document").center();
    ui.move_to(p);
    ui.event(Event::Mouse(iced::mouse::Event::WheelScrolled {
        delta: iced::mouse::ScrollDelta::Lines { x: 0., y: -24. },
    }));
    ui.at(200);
    assert_eq!(targets(&mut ui)[0], close);
    assert!(ui.find("Link").center_y() < close.y);
    ui.move_to(close.center());
    ui.down();
    ui.up();
    assert_eq!(ui.messages, [Msg::Toggle]);
}

#[test]
fn factory_recipe_and_scaled_labels_apply_to_both_halves() {
    let mut t = Theme::light();
    t.typography = t.typography.scaled(3.);
    let controls = t.widgets().recipe(Recipe::Expressive);
    let mut ui = ui(
        controls.split_button("Save", Msg::Action(0), [MenuItem::new("Copy", Msg::Other)]),
        410.,
        260.,
    );
    let b = targets(&mut ui);
    assert_eq!(b[0].height, 60.);
    assert_eq!(b[1].height, 60.);
    ui.rebuild(focus::scope(
        controls
            .extended_fab(icon::add().size(36.), "Add")
            .size(FabSize::Large)
            .on_press(Msg::Toggle),
    ));
    assert_eq!(targets(&mut ui)[0].height, 96.);
    ui.rebuild(focus::scope(
        controls
            .extended_fab(icon::add(), "Add")
            .size(FabSize::Large)
            .recipe(Recipe::Baseline)
            .on_press(Msg::Toggle),
    ));
    assert_eq!(ui.find("Add").x, 52.);
}

#[test]
#[ignore = "reference suite; run with --ignored"]
fn visual_references_action_families() {
    for dark in [false, true] {
        let case = themed_name("expressive-actions", dark);
        let t = theme(dark);
        let actions = widget::Column::with_children(
            SIZES
                .into_iter()
                .zip([FabColor::Primary, FabColor::Secondary, FabColor::Tertiary])
                .map(|(size, color)| {
                    let icon = || icon::add().size(size.icon_size());
                    widget::row![
                        fab(icon()).size(size).color(color).on_press(Msg::Toggle),
                        extended(size, true).color(color).accent(true),
                    ]
                    .spacing(24)
                    .align_y(iced::Alignment::Center)
                    .into()
                }),
        )
        .spacing(22);
        let mut ui = Harness::new(
            widget::container(actions).padding(24),
            Size::new(414., 332.),
            t.clone(),
        );
        ui.capture_at(0, &format!("{case}/sizes"));
        let sizes =
            widget::Column::with_children(SPLITS.into_iter().map(|size| split().size(size).into()))
                .spacing(14);
        let mut ui = Harness::new(
            widget::container(sizes).padding(18),
            Size::new(412., 478.),
            t.clone(),
        );
        ui.capture_at(0, &format!("{case}/split-sizes"));
        let variants = widget::column![
            split()
                .variant(ButtonVariant::Outlined)
                .leading(icon::add().size(20)),
            split().variant(ButtonVariant::Tonal).action_disabled(true),
            split().variant(ButtonVariant::Filled).menu_disabled(true),
            split().variant(ButtonVariant::Elevated),
        ]
        .spacing(16);
        let mut ui = Harness::new(
            widget::container(variants).padding(20),
            Size::new(244., 280.),
            t.clone(),
        );
        ui.capture_at(0, &format!("{case}/variants"));
        let mut ui = Harness::new(
            focus::scope(
                widget::container(split().size(ButtonSize::Medium))
                    .padding(20)
                    .align_right(Length::Fill),
            ),
            Size::new(310., 304.),
            t.clone().expressive(),
        );
        ui.at(0);
        ui.frame();
        tap(&mut ui, Named::Tab);
        ui.capture_at(500, &format!("{case}/split-focus"));
        tap(&mut ui, Named::Tab);
        tap(&mut ui, Named::ArrowDown);
        ui.at(510);
        ui.capture_at(546, &format!("{case}/turning"));
        ui.capture_at(1250, &format!("{case}/expanded"));
        tap(&mut ui, Named::Escape);
        ui.at(1260);
        ui.capture_at(2020, &format!("{case}/dismissed"));

        let mut ui = Harness::new(anchored(false, 204.), Size::new(262., 240.), t.clone());
        ui.capture_at(0, &format!("{case}/launcher"));
        tap(&mut ui, Named::Tab);
        ui.rebuild(anchored(true, 204.));
        ui.at(1);
        ui.capture_at(58, &format!("{case}/revealing"));
        ui.capture_at(740, &format!("{case}/pinned"));
        tap(&mut ui, Named::ArrowUp);
        ui.capture_at(1200, &format!("{case}/scrolled"));
        let bars = widget::column![
            bar(false, false),
            bar(false, true).vibrant(true),
            widget::row![bar(true, true), bar(true, true).vibrant(true)].spacing(20)
        ]
        .spacing(20);
        let mut ui = Harness::new(
            widget::container(bars).padding(20),
            Size::new(440., 498.),
            t.clone(),
        );
        ui.capture_at(0, &format!("{case}/toolbars"));
        let mut ui = Harness::new(
            focus::scope(widget::container(bar(false, true).vibrant(true)).padding(16)),
            Size::new(200., 300.),
            t.clone(),
        );
        ui.capture_at(0, &format!("{case}/compact"));
        tap(&mut ui, Named::Tab);
        tap(&mut ui, Named::End);
        tap(&mut ui, Named::Space);
        ui.at(1);
        ui.capture_at(690, &format!("{case}/overflow"));
    }
}
