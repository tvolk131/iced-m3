//! Responsive navigation, search and collection behavior with real iced input.
use super::{harness::Harness, icon, input::key, reference::Image, theme, themed_name};
use crate::{
    AppBarVariant, ButtonVariant, Element, MenuItem, NavigationItem, NavigationLayout, Recipe,
    TargetSize, Theme, TypeScale, app_bar, button, checkbox, focus, icon_button, list_item, menu,
    navigation_bar, navigation_rail, search_app_bar, search_bar, segmented_list, typography,
};
use iced::{
    Length, Rectangle, Size,
    advanced::widget::{Operation, operation::Focusable},
    keyboard::{self, key::Named},
    widget, window,
};

#[derive(Clone, Debug, PartialEq)]
enum Msg {
    Select(u8),
    Toggle(bool),
    Open,
    Close,
    Input(String),
    Submit,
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
fn tap(ui: &mut Harness<'_, Msg>, k: Named) {
    ui.tap_key(key(k));
}
fn targets(ui: &mut Harness<'_, Msg>) -> Vec<Rectangle> {
    #[derive(Default)]
    struct Targets(Vec<Rectangle>);
    impl Operation for Targets {
        fn traverse(&mut self, f: &mut dyn FnMut(&mut dyn Operation)) {
            f(self);
        }
        fn focusable(&mut self, _: Option<&widget::Id>, b: Rectangle, _: &mut dyn Focusable) {
            self.0.push(b);
        }
    }
    let mut op = Targets::default();
    ui.operate(&mut op);
    op.0
}
fn pixel(img: &Image, x: f32, y: f32) -> [u8; 4] {
    let offset = ((y * 2.) as u32 * img.width + (x * 2.) as u32) as usize * 4;
    img.pixels[offset..offset + 4].try_into().unwrap()
}
fn items() -> [NavigationItem<'static, u8, Msg>; 4] {
    [
        NavigationItem::new(0, "Home", icon::Icon),
        NavigationItem::new(1, "Browse", icon::Icon).disabled(true),
        NavigationItem::new(2, "Inbox", icon::Icon).badge(3),
        NavigationItem::new(3, "Create", icon::Icon).selected_icon(icon::add()),
    ]
}
fn bar() -> crate::NavigationBar<'static, u8, Msg> {
    navigation_bar(items(), Some(2))
        .recipe(Recipe::Expressive)
        .on_select(Msg::Select)
}
fn rail(expanded: bool) -> crate::NavigationRail<'static, u8, Msg> {
    navigation_rail(items(), Some(2))
        .recipe(Recipe::Expressive)
        .expanded(expanded)
        .on_select(Msg::Select)
}
#[test]
fn adaptive_layout_policy_keeps_existing_widths_and_factory_overrides() {
    use NavigationLayout::*;
    for (width, expected) in [
        (320., Bar),
        (600., Bar),
        (839., Bar),
        (840., Rail),
        (1199., Rail),
        (1200., ExpandedRail),
    ] {
        assert_eq!(
            NavigationLayout::for_recipe(width, Recipe::Expressive),
            expected
        );
        assert_eq!(
            NavigationLayout::for_recipe(width, Recipe::Baseline),
            NavigationLayout::for_width(width)
        );
    }
    assert_eq!(Rail.rail_width_for(Recipe::Expressive), 96.);
    assert_eq!(Rail.rail_width(), 80.);
    let widgets = Theme::light().widgets().recipe(Recipe::Expressive);
    let mut nav = ui(
        widgets
            .navigation_bar(items(), Some(2))
            .on_select(Msg::Select),
        390.,
        130.,
    );
    assert_eq!(targets(&mut nav)[0].height, 64.);
    let mut classic = ui(
        widgets
            .navigation_bar(items(), Some(2))
            .recipe(Recipe::Baseline)
            .on_select(Msg::Select),
        390.,
        130.,
    );
    assert!(
        classic.frame()
            == ui(
                navigation_bar(items(), Some(2)).on_select(Msg::Select),
                390.,
                130.
            )
            .frame()
    );
}
#[test]
fn resize_repositions_labels_and_retains_roving_focus() {
    let mut nav = ui(bar(), 320., 100.);
    let b = targets(&mut nav);
    assert_eq!(b.len(), 3);
    assert_eq!(b[0].size(), Size::new(80., 64.));
    assert_eq!(nav.find("Home").center_y(), 50.);
    tap(&mut nav, Named::Tab);
    tap(&mut nav, Named::Enter);
    tap(&mut nav, Named::ArrowRight);
    nav.resize(Size::new(600., 100.));
    assert_eq!(nav.find("Home").center_y(), 32.);
    tap(&mut nav, Named::Space);
    let medium = targets(&mut nav);
    nav.resize(Size::new(800., 100.));
    assert_eq!(targets(&mut nav)[0].width, medium[0].width);
    assert_eq!(targets(&mut nav)[0].x, 100.);
    tap(&mut nav, Named::ArrowRight);
    tap(&mut nav, Named::Enter);
    assert_eq!(
        nav.messages,
        [Msg::Select(2), Msg::Select(3), Msg::Select(0)]
    );
    let mut vertical = ui(bar().horizontal(false), 720., 100.);
    assert_eq!(vertical.find("Home").center_y(), 50.);
    let mut horizontal = ui(bar().horizontal(true), 540., 100.);
    assert_eq!(horizontal.find("Home").center_y(), 32.);
}
#[test]
fn rail_spans_the_target_width_and_preserves_focus_across_expansion() {
    for narrow in [false, true] {
        let mut nav = ui(rail(false).narrow(narrow), 340., 420.);
        let width = if narrow { 80. } else { 96. };
        let b = targets(&mut nav);
        assert_eq!(
            b[0],
            Rectangle {
                x: 0.,
                y: 44.,
                width,
                height: 64.
            }
        );
        nav.move_to((width - 1., b[0].center_y()));
        nav.down();
        nav.up();
        tap(&mut nav, Named::ArrowDown);
        nav.rebuild(focus::scope(rail(true).narrow(narrow)));
        nav.at(10);
        nav.at(500);
        assert_eq!(targets(&mut nav)[0].width, 280.);
        tap(&mut nav, Named::Enter);
        nav.move_to((278., b[0].center_y()));
        nav.down();
        nav.up();
        assert_eq!(
            nav.messages,
            [Msg::Select(0), Msg::Select(2), Msg::Select(0)]
        );
    }
}
#[test]
fn centered_rails_keep_header_footer_and_last_item_reachable() {
    let make = || {
        rail(false)
            .centered(true)
            .header(button("Top").padding(0).on_press(Msg::Open))
            .footer(button("End").padding(0).on_press(Msg::Close))
    };
    let mut nav = ui(make(), 240., 620.);
    assert!(nav.find("Home").y > 150.);
    nav.resize(Size::new(240., 340.));
    tap(&mut nav, Named::Tab);
    tap(&mut nav, Named::Space);
    tap(&mut nav, Named::Tab);
    tap(&mut nav, Named::End);
    tap(&mut nav, Named::Enter);
    nav.at(60);
    assert!(nav.find("Create").y < nav.find("End").y);
    tap(&mut nav, Named::Tab);
    tap(&mut nav, Named::Enter);
    assert_eq!(nav.messages, [Msg::Open, Msg::Select(3), Msg::Close]);
}
fn header(variant: AppBarVariant, progress: f32, subtitle: bool) -> crate::AppBar<'static, Msg> {
    let action = |label, message| {
        button(label)
            .width(48)
            .padding(0)
            .variant(ButtonVariant::Text)
            .target_size(TargetSize::Touch)
            .on_press(message)
    };
    let h = app_bar("Projects")
        .recipe(Recipe::Expressive)
        .variant(variant)
        .leading(action("Back", Msg::Close))
        .action(action("New", Msg::Open))
        .collapse(progress)
        .scrolled(progress > 0.);
    if subtitle {
        h.subtitle("Personal workspace")
    } else {
        h
    }
}
#[test]
fn flexible_bars_collapse_both_lines_without_covering_actions() {
    use AppBarVariant::*;
    for (variant, short, tall) in [(Small, 64., 64.), (Medium, 112., 136.), (Large, 120., 152.)] {
        for subtitle in [false, true] {
            let height = if subtitle { tall } else { short };
            let view = |p| {
                widget::column![
                    header(variant, p, subtitle).centered(true),
                    button("After").padding(0).on_press(Msg::Submit)
                ]
            };
            let mut nav = ui(view(0.), 320., 240.);
            assert_eq!(targets(&mut nav)[2].y, height);
            for step in 0..=10 {
                let p = step as f32 / 10.;
                nav.rebuild(focus::scope(view(p)));
                let title = nav.find("Projects");
                let b = targets(&mut nav);
                assert_eq!(b[0].size(), Size::new(48., 48.));
                assert!((title.center_x() - 160.).abs() < 0.01);
                if title.y < b[0].y + b[0].height {
                    assert!(title.x >= b[0].x + b[0].width && title.x + title.width <= b[1].x);
                }
                if subtitle {
                    let line = nav.find("Personal workspace");
                    assert!(line.y + 0.01 >= title.y + title.height);
                    assert!(line.y + line.height <= b[2].y + 0.01);
                }
            }
            assert_eq!(targets(&mut nav)[2].y, 64.);
            nav.click("Back");
            nav.click("New");
            assert_eq!(nav.messages, [Msg::Close, Msg::Open]);
        }
    }
}
#[test]
fn scaled_titles_and_rail_labels_grow_instead_of_overlapping() {
    let mut theme = Theme::light();
    theme.typography = theme.typography.scaled(2.);
    let widgets = theme.widgets().recipe(Recipe::Expressive);
    let mut app = ui(
        widget::column![
            widgets
                .app_bar("Title")
                .variant(AppBarVariant::Large)
                .subtitle("Subtitle"),
            button("After").on_press(Msg::Open)
        ],
        440.,
        300.,
    );
    let subtitle = app.find("Subtitle");
    assert!(subtitle.y + subtitle.height < targets(&mut app)[0].y);
    let mut nav = ui(
        widgets
            .navigation_rail(items(), Some(0))
            .on_select(Msg::Select),
        280.,
        540.,
    );
    assert!(targets(&mut nav)[0].height > 64.);
}
fn filters(selected: [bool; 2], vibrant: bool) -> crate::Menu<'static, Msg> {
    menu(
        "Filter",
        [
            MenuItem::new("Unread", Msg::Select(0))
                .selected(selected[0])
                .leading(icon::add().size(20)),
            MenuItem::new("Unavailable", Msg::Open).disabled(true),
            MenuItem::new("Pinned", Msg::Select(1))
                .selected(selected[1])
                .shortcut("P"),
            MenuItem::group_break(),
            MenuItem::submenu(
                "Folder",
                [
                    MenuItem::new("Team", Msg::Select(2)),
                    MenuItem::new("Private", Msg::Select(3)),
                ],
            ),
            MenuItem::separator(),
            MenuItem::new("Archived", Msg::Select(4)).supporting_text("Includes old mail"),
        ],
    )
    .recipe(Recipe::Expressive)
    .multi_select(true)
    .vibrant(vibrant)
    .width(256.)
}
#[test]
fn multi_select_preserves_focus_skips_disabled_and_keeps_selections_open() {
    let mut nav = ui(filters([false, false], false), 560., 440.);
    tap(&mut nav, Named::Tab);
    tap(&mut nav, Named::ArrowDown);
    nav.at(60);
    tap(&mut nav, Named::Enter);
    nav.rebuild(focus::scope(filters([true, false], false)));
    nav.at(120);
    tap(&mut nav, Named::ArrowDown);
    tap(&mut nav, Named::Space);
    assert_eq!(nav.messages, [Msg::Select(0), Msg::Select(1)]);
    nav.rebuild(focus::scope(filters([true, true], true)));
    nav.at(180);
    nav.click("Unavailable");
    nav.click("Unread");
    nav.click("Pinned");
    assert_eq!(
        nav.messages,
        [
            Msg::Select(0),
            Msg::Select(1),
            Msg::Select(0),
            Msg::Select(1)
        ]
    );
    tap(&mut nav, Named::Escape);
    nav.at(440);
    tap(&mut nav, Named::Enter);
    nav.at(600);
    nav.click("Archived");
    assert_eq!(nav.messages.last(), Some(&Msg::Select(4)));
}
#[test]
fn multi_select_keeps_submenus_open_and_restores_focus_one_level_at_a_time() {
    let mut nav = ui(filters([false, false], true), 660., 440.);
    tap(&mut nav, Named::Tab);
    tap(&mut nav, Named::Enter);
    nav.at(60);
    nav.tap_key(key(keyboard::Key::Character("f".into())));
    tap(&mut nav, Named::ArrowRight);
    nav.at(100);
    tap(&mut nav, Named::Space);
    nav.rebuild(focus::scope(filters([true, false], true)));
    nav.at(200);
    tap(&mut nav, Named::ArrowDown);
    tap(&mut nav, Named::Enter);
    tap(&mut nav, Named::Escape);
    nav.at(310);
    tap(&mut nav, Named::Home);
    tap(&mut nav, Named::Space);
    assert_eq!(
        nav.messages,
        [Msg::Select(2), Msg::Select(3), Msg::Select(0)]
    );
}
#[test]
fn vertical_menu_colors_and_item_targets_follow_the_palette() {
    let c = Theme::light().colors;
    for (vibrant, paper, active) in [
        (false, c.surface_container_low, c.tertiary_container),
        (true, c.tertiary_container, c.tertiary),
    ] {
        let mut nav = ui(filters([true, false], vibrant), 560., 440.);
        nav.click("Filter");
        nav.at(50);
        nav.at(400);
        let first = nav.find("Unread");
        let next = nav.find("Unavailable");
        assert_eq!(next.center_y() - first.center_y(), 50.);
        let img = nav.frame();
        assert_eq!(pixel(&img, 24., first.center_y()), active.into_rgba8());
        assert_eq!(pixel(&img, 24., next.center_y()), paper.into_rgba8());
        nav.move_to((500., 405.));
        nav.down();
        nav.up();
        nav.at(600);
        assert!(nav.messages.is_empty());
    }
}
#[test]
fn menu_groups_share_a_single_surface_only_when_scrolling() {
    let mut theme = Theme::light().reduced_motion(true);
    theme.shadows = false;
    let mut nav = Harness::new(
        filters([false, false], true),
        Size::new(360., 480.),
        theme.clone(),
    );
    nav.at(0);
    nav.frame();
    nav.click("Filter");
    nav.at(25);
    nav.at(60);
    let y = (nav.find("Pinned").center_y() + nav.find("Folder").center_y()) / 2.;
    assert_eq!(
        pixel(&nav.frame(), 68., y),
        theme.colors.surface.into_rgba8()
    );
    nav.resize(Size::new(360., 280.));
    nav.at(90);
    assert_eq!(
        pixel(&nav.frame(), 68., y),
        theme.colors.tertiary_container.into_rgba8()
    );
    nav.resize(Size::new(360., 480.));
    nav.at(120);
    nav.click("Folder");
    nav.at(200);
    nav.click("Team");
    assert_eq!(nav.messages, [Msg::Select(2)]);
}

fn grouped(selected: [bool; 2]) -> Element<'static, Msg> {
    widget::container(segmented_list([
        list_item("Inbox")
            .selected(selected[0])
            .on_press(Msg::Select(0))
            .trailing(checkbox(false).on_toggle(Msg::Toggle)),
        list_item("Work")
            .selected(selected[1])
            .on_press(Msg::Select(1))
            .supporting_text("Team updates"),
        list_item("Archive")
            .leading(icon::Icon)
            .on_press(Msg::Select(2))
            .overline("Earlier")
            .supporting_text("Read only")
            .disabled(true),
    ]))
    .padding(12)
    .style(|t: &Theme| widget::container::Style {
        background: Some(t.colors.surface_container_high.into()),
        ..Default::default()
    })
    .into()
}
#[test]
fn segmented_list_separates_gaps_row_and_nested_controls() {
    let mut nav = ui(grouped([false, true]), 360., 290.);
    let b = targets(&mut nav);
    assert_eq!(b.len(), 3);
    assert_eq!(b[0].height, 68.);
    assert_eq!(b[2].y, b[0].y + b[0].height + 2.);
    nav.move_to((56., b[2].y - 1.));
    nav.down();
    nav.up();
    assert!(nav.messages.is_empty());
    nav.move_to(b[1].center());
    nav.down();
    nav.up();
    nav.click("Inbox");
    nav.click("Work");
    nav.click("Archive");
    assert_eq!(
        nav.messages,
        [Msg::Toggle(true), Msg::Select(0), Msg::Select(1)]
    );
}

fn search(open: bool, query: &str) -> crate::Search<'static, Msg> {
    search_bar("Find projects", query)
        .recipe(Recipe::Expressive)
        .open(open)
        .on_open(Msg::Open)
        .on_close(Msg::Close)
        .on_input(Msg::Input)
        .on_submit(Msg::Submit)
        .results(segmented_list([
            list_item("Design system")
                .leading(icon::Icon)
                .on_press(Msg::Select(0)),
            list_item("Project plan")
                .leading(icon::Icon)
                .on_press(Msg::Select(1))
                .supporting_text("Updated today"),
        ]))
}
fn global(open: bool, query: &str) -> crate::SearchAppBar<'static, Msg> {
    let icon = |id| {
        icon_button(icon::add())
            .target_size(TargetSize::Touch)
            .on_press(Msg::Select(id))
    };
    search_app_bar(search(open, query).trailing(icon(2)))
        .leading(icon(3))
        .action(icon(4))
}
#[test]
fn search_app_bar_slots_are_separate_targets_and_the_middle_stops_growing() {
    for width in [320., 600., 900., 1640.] {
        let mut nav = ui(global(false, ""), width, 460.);
        let b = targets(&mut nav);
        assert_eq!(b.len(), 4);
        let available: f32 = width - 16. - 8. - 96.;
        assert_eq!(
            b[1].width,
            (available / 2.).clamp(312., 720.).min(available)
        );
        assert_eq!(b[1].center_x(), width / 2.);
        assert!(b[1].contains(b[2].center()));
        for i in [0, 2, 3] {
            nav.move_to(b[i].center());
            nav.down();
            nav.up();
        }
        nav.click("Find projects");
        assert_eq!(
            nav.messages,
            [Msg::Select(3), Msg::Select(2), Msg::Select(4), Msg::Open]
        );
    }
}
#[test]
fn contained_search_reflows_between_docked_and_full_screen_with_query_focus() {
    let mut nav = ui(global(false, ""), 840., 480.);
    tap(&mut nav, Named::Tab);
    tap(&mut nav, Named::Tab);
    tap(&mut nav, Named::Enter);
    nav.rebuild(focus::scope(global(true, "")));
    nav.at(10);
    nav.at(80);
    let docked = nav.find("Design system");
    assert!(docked.x > 180.);
    nav.event(key(keyboard::Key::Character("d".into())).text("d").press());
    nav.rebuild(focus::scope(global(true, "d")));
    nav.resize(Size::new(390., 500.));
    nav.at(130);
    assert!(nav.find("Design system").x < 120.);
    tap(&mut nav, Named::Enter);
    nav.click("Project plan");
    tap(&mut nav, Named::Escape);
    assert_eq!(
        nav.messages,
        [
            Msg::Open,
            Msg::Input("d".into()),
            Msg::Submit,
            Msg::Select(1),
            Msg::Close
        ]
    );
    nav.rebuild(focus::scope(global(false, "d")));
    nav.at(250);
    tap(&mut nav, Named::Tab);
    tap(&mut nav, Named::Space);
    assert_eq!(nav.messages.last(), Some(&Msg::Select(2)));
}
#[test]
fn contained_search_is_bounded_and_captures_outside_clicks() {
    let mut nav = ui(search(false, ""), 650., 390.);
    let closed = targets(&mut nav)[0];
    assert_eq!(closed.x, 24.);
    assert_eq!(closed.width, 602.);
    nav.rebuild(focus::scope(search(true, "").height(900.)));
    nav.at(30);
    nav.at(80);
    let b = targets(&mut nav);
    assert!(b.iter().all(|t| t.y + t.height <= 260.));
    // The first 48px action is inset by 4px inside the focused field.
    assert_eq!(b[0].x - 4., closed.x - 12.);
    assert_eq!(b[0].width, 48.);
    nav.move_to((40., 302.));
    nav.down();
    nav.up();
    assert_eq!(nav.messages, [Msg::Close]);
}
#[test]
fn opening_search_cancels_a_press_on_a_trailing_action() {
    let mut nav = ui(global(false, ""), 740., 500.);
    let trailing = targets(&mut nav)[2];
    nav.move_to(trailing.center());
    nav.down();
    nav.rebuild(focus::scope(global(true, "")));
    nav.at(10);
    nav.rebuild(focus::scope(global(false, "")));
    nav.at(100);
    nav.up();
    assert!(nav.messages.is_empty());
    nav.down();
    nav.up();
    assert_eq!(nav.messages, [Msg::Select(2)]);
}
#[test]
fn selected_artwork_and_long_labels_fit_each_destination() {
    let mut theme = Theme::light();
    theme.typography = theme.typography.scaled(2.);
    let view = |active_icon: bool| {
        let mut items = items();
        items[0] = NavigationItem::new(0, "Shared workspaces", icon::Icon);
        if !active_icon {
            items[3] = NavigationItem::new(3, "Create", icon::Icon);
        }
        theme
            .widgets()
            .recipe(Recipe::Expressive)
            .navigation_bar(items, Some(3))
            .on_select(Msg::Select)
    };
    for width in [320., 600.] {
        let mut nav = ui(view(true), width, 128.);
        let label = nav.find("Shared workspaces");
        let target = targets(&mut nav)[0];
        assert!(label.x >= target.x && label.x + label.width <= target.x + target.width);
        let first = nav.frame();
        nav.rebuild(focus::scope(view(false)));
        assert!(first != nav.frame());
    }
}
#[test]
fn short_single_select_menu_scrolls_to_typeahead_and_dismisses_on_accept() {
    let options = || {
        menu(
            "Projects",
            (0..12).map(|i| {
                MenuItem::new(
                    if i == 11 {
                        "Zoom".into()
                    } else {
                        format!("Item {i}")
                    },
                    Msg::Select(i),
                )
            }),
        )
        .recipe(Recipe::Expressive)
        .max_height(152.)
    };
    let mut nav = ui(options(), 420., 330.);
    tap(&mut nav, Named::Tab);
    tap(&mut nav, Named::ArrowDown);
    nav.at(30);
    nav.tap_key(key(keyboard::Key::Character("z".into())));
    nav.at(60);
    assert!(nav.find("Zoom").y < 196.);
    tap(&mut nav, Named::Enter);
    nav.at(450);
    tap(&mut nav, Named::Enter);
    nav.at(490);
    tap(&mut nav, Named::Enter);
    assert_eq!(nav.messages, [Msg::Select(11), Msg::Select(0)]);
}
#[test]
fn selected_list_corners_change_and_settle_after_interruption() {
    let mut nav = Harness::new(
        grouped([false, false]),
        Size::new(340., 282.),
        Theme::light().expressive(),
    );
    nav.at(0);
    let before = nav.frame();
    let c = Theme::light().colors;
    assert_eq!(pixel(&before, 14., 84.), c.surface.into_rgba8());
    nav.rebuild(grouped([true, true]));
    nav.at(10);
    nav.at(50);
    nav.rebuild(grouped([false, false]));
    nav.at(51);
    nav.at(800);
    assert!(before == nav.frame());
    nav.set_theme(Theme::light().reduced_motion(true));
    nav.frame();
    nav.rebuild(grouped([true, true]));
    nav.at(810);
    let selected = nav.frame();
    assert_eq!(
        pixel(&selected, 14., 84.),
        c.surface_container_high.into_rgba8()
    );
    assert_eq!(
        pixel(&selected, 22., 105.),
        c.secondary_container.into_rgba8()
    );
    assert_eq!(nav.at(830), window::RedrawRequest::Wait);
}

#[test]
#[ignore = "reference suite; run with --ignored"]
fn visual_references_expressive_navigation() {
    use AppBarVariant::*;
    for dark in [false, true] {
        let t = theme(dark).expressive();
        let case = themed_name("expressive-navigation", dark);
        let mut ui = Harness::new(focus::scope(bar()), Size::new(360., 64.), t.clone());
        ui.capture_at(0, &format!("{case}/compact"));
        tap(&mut ui, Named::Tab);
        tap(&mut ui, Named::ArrowRight);
        ui.resize(Size::new(680., 64.));
        ui.capture_at(350, &format!("{case}/horizontal"));
        let mut ui = Harness::new(
            widget::row![
                rail(false).narrow(true),
                rail(false).centered(true),
                rail(true)
            ]
            .spacing(16),
            Size::new(488., 368.),
            t.clone(),
        );
        ui.capture_at(0, &format!("{case}/rails"));
        let mut ui = Harness::new(
            widget::column![
                header(Large, 0., true),
                header(Medium, 0., true).centered(true),
                header(Large, 0.5, true),
                header(Medium, 1., true).centered(true)
            ]
            .spacing(8),
            Size::new(390., 484.),
            t.clone(),
        );
        ui.capture_at(0, &format!("{case}/titles"));
        let mut ui = Harness::new(grouped([false, true]), Size::new(342., 262.), t.clone());
        ui.capture_at(0, &format!("{case}/list"));
        ui.rebuild(grouped([true, false]));
        ui.at(1);
        ui.capture_at(48, &format!("{case}/selection"));
        ui.capture_at(720, &format!("{case}/selected"));
        for (vibrant, stage) in [(false, "standard"), (true, "vibrant")] {
            let mut ui = Harness::new(
                focus::scope(widget::container(filters([true, true], vibrant)).padding(16)),
                Size::new(320., 416.),
                t.clone(),
            );
            ui.at(0);
            ui.frame();
            tap(&mut ui, Named::Tab);
            tap(&mut ui, Named::Enter);
            ui.at(1);
            ui.capture_at(750, &format!("{case}/{stage}"));
        }
        let mut ui = Harness::new(
            focus::scope(filters([true, false], true)),
            Size::new(548., 388.),
            t.clone(),
        );
        ui.at(0);
        ui.frame();
        tap(&mut ui, Named::Tab);
        tap(&mut ui, Named::Enter);
        ui.at(10);
        ui.at(700);
        ui.tap_key(key(keyboard::Key::Character("f".into())));
        tap(&mut ui, Named::ArrowRight);
        ui.at(710);
        ui.capture_at(1420, &format!("{case}/cascade"));
        for (width, name) in [(390., "full"), (740., "docked")] {
            let view = |open| {
                widget::column![
                    global(open, "design"),
                    widget::container(typography("All projects", TypeScale::TitleMedium))
                        .padding(24)
                        .width(Length::Fill)
                ]
            };
            let mut ui = Harness::new(view(false), Size::new(width, 410.), t.clone());
            ui.at(0);
            if width > 600. {
                ui.capture(&format!("{case}/search-bar"));
            }
            ui.frame();
            ui.rebuild(view(true));
            ui.at(1);
            ui.at(850);
            ui.operate(&mut iced::advanced::widget::operation::focusable::unfocus::<()>());
            ui.capture(&format!("{case}/{name}"));
        }
    }
}
