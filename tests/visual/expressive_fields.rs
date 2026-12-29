//! Behavioral checks for both field editors and the selectable chip layouts.
use super::{harness::Harness, icon, input::key, reference::Image, theme, themed_name};
use crate::{
    Element, Recipe, SelectOption, TargetSize, TextFieldVariant, Theme, button, filter_chip, focus,
    input_chip, select, text_area, text_field,
};
use iced::{
    Event, Point, Rectangle, Size,
    advanced::{
        clipboard, input_method,
        widget::{Operation, operation::Focusable},
    },
    keyboard::{self, Modifiers, key::Named},
    widget::{self, text_editor},
    window,
};
use std::cell::Cell;

#[derive(Clone, Debug, PartialEq)]
enum Msg {
    Input(String),
    Edit(text_editor::Action),
    Choose(u8),
    Submit,
    Action,
    Secondary,
}

fn view<'a>(content: impl Into<Element<'a, Msg>>) -> Harness<'a, Msg> {
    Harness::new(
        focus::scope(content),
        Size::new(320., 340.),
        Theme::light().reduced_motion(true),
    )
}
fn click(ui: &mut Harness<'_, Msg>, p: impl Into<Point>) {
    ui.move_to(p);
    ui.down();
    ui.up();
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
fn pixel(image: &Image, x: f32, y: f32) -> [u8; 4] {
    let offset = ((y * 2.) as u32 * image.width + (x * 2.) as u32) as usize * 4;
    image.pixels[offset..offset + 4].try_into().unwrap()
}
fn character(c: &str) -> keyboard::Key {
    keyboard::Key::Character(c.into())
}
fn options() -> [SelectOption<u8>; 3] {
    [
        SelectOption::new(1, "Alpine"),
        SelectOption::new(2, "Cloud").disabled(true),
        SelectOption::new(3, "Stream"),
    ]
}

#[derive(Default)]
struct Clipboard(Option<String>);
impl clipboard::Clipboard for Clipboard {
    fn write(&mut self, _: clipboard::Kind, text: String) {
        self.0 = Some(text)
    }
    fn read(&self, _: clipboard::Kind) -> Option<String> {
        self.0.clone()
    }
}
fn shortcut(ui: &mut Harness<'_, Msg>, c: &str, clipboard: &mut Clipboard) {
    ui.event(Event::Keyboard(keyboard::Event::ModifiersChanged(
        Modifiers::COMMAND,
    )));
    let key = key(character(c)).modifiers(Modifiers::COMMAND);
    ui.event_with_clipboard(key.press(), clipboard);
    ui.event_with_clipboard(key.release(), clipboard);
    ui.event(Event::Keyboard(keyboard::Event::ModifiersChanged(
        Modifiers::empty(),
    )));
}

#[test]
fn read_only_values_support_native_selection_and_copy_but_never_mutate_or_submit() {
    for recipe in [Recipe::Expressive, Recipe::Baseline] {
        let build = |read_only| {
            focus::scope(
                text_field("Ref", "Café 42")
                    .recipe(recipe)
                    .read_only(read_only)
                    .on_input(Msg::Input)
                    .on_paste(Msg::Input)
                    .on_submit(Msg::Submit),
            )
        };
        let mut ui = Harness::new(build(true), Size::new(240., 120.), Theme::light());
        let mut clipboard = Clipboard::default();
        ui.tap_key(key(Named::Tab));
        shortcut(&mut ui, "a", &mut clipboard);
        shortcut(&mut ui, "c", &mut clipboard);
        assert_eq!(clipboard.0.as_deref(), Some("Café 42"));
        clipboard.0 = Some("Replacement".into());
        shortcut(&mut ui, "x", &mut clipboard);
        shortcut(&mut ui, "v", &mut clipboard);
        ui.tap_key(key(character("z")).text("z"));
        ui.tap_key(key(Named::Delete));
        ui.tap_key(key(Named::Enter));
        ui.event(Event::InputMethod(input_method::Event::Commit("例".into())));
        assert!(ui.messages.is_empty());
        assert_eq!(clipboard.0.as_deref(), Some("Replacement"));
        ui.rebuild(build(false));
        shortcut(&mut ui, "v", &mut clipboard);
        assert_eq!(ui.messages, [Msg::Input("Replacement".into())]);
    }
    let mut ui = view(text_field("Ref", "X").disabled(true).read_only(true));
    assert!(targets(&mut ui).is_empty());
    ui.rebuild(focus::scope(text_field("Ref", "X").read_only(true)));
    assert_eq!(targets(&mut ui).len(), 1);
}

#[test]
fn editable_fields_keep_native_selection_through_recipe_and_counter_changes() {
    let mut ui = view(text_field("Name", "Old").on_input(Msg::Input));
    ui.tap_key(key(Named::Tab));
    shortcut(&mut ui, "a", &mut Clipboard::default());
    ui.rebuild(focus::scope(
        text_field("Name", "Old")
            .recipe(Recipe::Expressive)
            .character_counter(2)
            .on_input(Msg::Input),
    ));
    ui.event(Event::InputMethod(input_method::Event::Opened));
    ui.event(Event::InputMethod(input_method::Event::Preedit(
        "a".into(),
        None,
    )));
    assert!(ui.messages.is_empty());
    ui.event(Event::InputMethod(input_method::Event::Commit(
        "Düsseldorf".into(),
    )));
    assert_eq!(ui.messages, [Msg::Input("Düsseldorf".into())]);
}

#[test]
fn unicode_counter_reserves_an_independent_column_and_uses_a_soft_limit() {
    let build = |value: &str, limit, help: &str| {
        text_field("Label", value)
            .recipe(Recipe::Expressive)
            .character_counter(limit)
            .supporting_text(help)
            .on_input(Msg::Input)
    };
    let img = |value: &str, limit, help: &str| view(build(value, limit, help)).frame();
    let plain = img("ab", 2, "Help");
    let combined = img(
        "e\u{301}👩‍💻",
        2,
        "Some long supporting text that has to wrap over several lines",
    );
    let exceeded = img("abc", 2, "Help");
    assert!(plain.crop(536, 112, 104, 40) == combined.crop(536, 112, 104, 40));
    assert!(plain.crop(536, 112, 104, 40) != exceeded.crop(536, 112, 104, 40));
    assert_ne!(pixel(&plain, 100., 0.), pixel(&exceeded, 100., 0.));
    let mut ui = view(build("ab", 2, "Help"));
    ui.tap_key(key(Named::Tab));
    ui.tap_key(key(character("c")).text("c"));
    assert_eq!(ui.messages, [Msg::Input("abc".into())]);
}

#[test]
fn clear_is_deferred_has_its_own_target_and_yields_to_explicit_actions() {
    let calls = Cell::new(0);
    let field = || {
        text_field("Name", "River")
            .on_input(|value| {
                calls.set(calls.get() + 1);
                Msg::Input(value)
            })
            .recipe(Recipe::Expressive)
    };
    let mut ui = view(field());
    let b = targets(&mut ui);
    assert_eq!(b.len(), 2);
    assert_eq!(b[1].size(), Size::new(48., 48.));
    assert_eq!(calls.get(), 0);
    click(&mut ui, b[1].center());
    assert_eq!(ui.messages, [Msg::Input(String::new())]);
    assert_eq!(calls.get(), 1);
    ui.rebuild(focus::scope(
        field().trailing_action(icon::add(), Msg::Action),
    ));
    click(&mut ui, b[1].center());
    assert_eq!(ui.messages.last(), Some(&Msg::Action));
    ui.rebuild(focus::scope(field().clear_button(false)));
    assert_eq!(targets(&mut ui).len(), 1);
    ui.rebuild(focus::scope(field().disabled(true)));
    assert!(targets(&mut ui).is_empty());
}

#[test]
fn held_clear_cannot_fire_a_replacement_action() {
    let field = || {
        text_field("City", "Berlin")
            .recipe(Recipe::Expressive)
            .on_input(Msg::Input)
    };
    let mut ui = view(field());
    let clear = targets(&mut ui)[1];
    ui.move_to(clear.center());
    ui.down();
    ui.rebuild(focus::scope(
        field().trailing_action(icon::add(), Msg::Action),
    ));
    ui.up();
    assert!(ui.messages.is_empty());
    click(&mut ui, clear.center());
    assert_eq!(ui.messages, [Msg::Action]);
}

#[test]
fn select_only_opens_for_the_finger_that_pressed_it() {
    use iced::touch::{Event::*, Finger};
    let mut ui = view(
        select("Project", options(), None)
            .recipe(Recipe::Expressive)
            .on_select(Msg::Choose),
    );
    let position = Point::new(20., 20.);
    let id = Finger(4);
    ui.at(0);
    let closed = ui.frame().crop(0, 145, 500, 330);
    ui.move_to(position);
    ui.event(Event::Touch(FingerPressed { id, position }));
    ui.event(Event::Touch(FingerLifted {
        id: Finger(5),
        position,
    }));
    ui.event(Event::Touch(FingerLost { id, position }));
    ui.event(Event::Touch(FingerLifted { id, position }));
    ui.at(100);
    assert!(ui.frame().crop(0, 145, 500, 330) == closed);
    ui.event(Event::Touch(FingerPressed { id, position }));
    ui.event(Event::Touch(FingerLifted { id, position }));
    ui.at(400);
    ui.click("Stream");
    assert_eq!(ui.messages, [Msg::Choose(3)]);
}

#[test]
fn both_variants_and_selects_share_geometry_and_overrides_win() {
    let mut theme = Theme::light().expressive();
    let configured = theme.widgets().recipe(Recipe::Expressive);
    for variant in [TextFieldVariant::Filled, TextFieldVariant::Outlined] {
        let field = || {
            configured
                .text_field("Value", "Alpine")
                .on_input(Msg::Input)
        };
        let mut ui = view(field().variant(variant).leading(icon::add()));
        assert_eq!(targets(&mut ui)[0].height, 56.);
        assert_eq!(targets(&mut ui)[0].y, 0.);
        let baseline = view(
            text_field("Value", "Alpine")
                .variant(variant)
                .on_input(Msg::Input),
        )
        .frame();
        assert!(baseline == view(field().variant(variant).recipe(Recipe::Baseline)).frame());
        assert!(baseline == view(field().recipe(Recipe::Baseline).variant(variant)).frame());
        assert!(baseline != view(field().variant(variant)).frame());
        let mut select_ui = view(
            configured
                .select("Value", options(), Some(1))
                .variant(variant)
                .supporting_text("Choose a project")
                .on_select(Msg::Choose),
        );
        assert_eq!(
            targets(&mut select_ui)[0],
            Rectangle::new(Point::ORIGIN, Size::new(240., 56.))
        );
        select_ui.tap_key(key(Named::Tab));
        select_ui.tap_key(key(Named::ArrowDown));
        select_ui.at(150);
        select_ui.tap_key(key(Named::ArrowDown));
        select_ui.tap_key(key(Named::Enter));
        assert_eq!(select_ui.messages, [Msg::Choose(3)]);
    }
    theme.typography = theme.typography.scaled(2.);
    let mut ui = view(
        theme
            .widgets()
            .text_field("Scaled", "")
            .recipe(Recipe::Expressive)
            .on_input(Msg::Input),
    );
    assert_eq!(targets(&mut ui)[0].height, 96.);
}

#[test]
fn filled_has_no_underline_and_outlined_has_no_notch() {
    for dark in [false, true] {
        let theme = theme(dark);
        for variant in [TextFieldVariant::Filled, TextFieldVariant::Outlined] {
            let mut ui = Harness::new(
                focus::scope(
                    text_field("Floating label", "Value")
                        .recipe(Recipe::Expressive)
                        .variant(variant)
                        .on_input(Msg::Input),
                ),
                Size::new(264., 96.),
                theme.clone(),
            );
            ui.at(0);
            let image = ui.frame();
            let bg = pixel(&image, 0., 90.);
            assert_eq!(pixel(&image, 0., 0.), bg);
            let edge = pixel(&image, 72., 0.);
            assert_ne!(edge, bg);
            assert_eq!(edge, pixel(&image, 150., 55.5));
            let inside = pixel(&image, 150., 34.);
            assert_eq!(inside == edge, variant == TextFieldVariant::Filled);
            assert_eq!(inside == bg, variant == TextFieldVariant::Outlined);
            ui.tap_key(key(Named::Tab));
            ui.at(500);
            assert_eq!(pixel(&ui.frame(), 150., 55.5), edge);
        }
    }
}

fn completion(value: &str) -> Element<'static, Msg> {
    focus::scope(widget::column![
        text_field("City", value)
            .recipe(Recipe::Expressive)
            .clear_button(false)
            .suggestions(["Austin", "Boston", "Berlin", "Oslo"])
            .on_input(Msg::Input)
            .on_submit(Msg::Submit),
        button("Continue").on_press(Msg::Action)
    ])
}
#[test]
fn completion_keeps_typing_and_arrows_in_their_respective_controls() {
    let mut ui = Harness::new(
        completion(""),
        Size::new(320., 340.),
        Theme::light().reduced_motion(true),
    );
    ui.at(0);
    ui.frame();
    ui.tap_key(key(Named::Tab));
    ui.at(50);
    ui.tap_key(key(character("b")).text("b"));
    assert_eq!(ui.messages, [Msg::Input("b".into())]);
    ui.rebuild(completion("b"));
    ui.at(100);
    ui.tap_key(key(Named::ArrowDown));
    ui.tap_key(key(Named::ArrowDown));
    ui.tap_key(key(Named::Enter));
    assert_eq!(ui.messages.last(), Some(&Msg::Input("Berlin".into())));
    ui.rebuild(completion("Berlin"));
    ui.at(200);
    ui.tap_key(key(character("s")).text("s"));
    assert_eq!(ui.messages.last(), Some(&Msg::Input("Berlins".into())));
    ui.rebuild(completion("Berlins"));
    ui.at(250);
    ui.tap_key(key(Named::Enter));
    assert_eq!(ui.messages.last(), Some(&Msg::Submit));
}

#[test]
fn suggestions_dismiss_on_escape_and_tab_and_reopen_with_up() {
    let mut ui = Harness::new(
        completion("B"),
        Size::new(320., 340.),
        Theme::light().reduced_motion(true),
    );
    ui.at(0);
    ui.frame();
    ui.tap_key(key(Named::Tab));
    ui.at(50);
    ui.tap_key(key(Named::Escape));
    ui.at(150);
    ui.tap_key(key(Named::ArrowUp));
    ui.at(250);
    ui.tap_key(key(Named::Enter));
    assert_eq!(ui.messages, [Msg::Input("Berlin".into())]);
    ui.rebuild(completion("Berlin"));
    ui.at(350);
    ui.tap_key(key(Named::ArrowDown));
    ui.at(450);
    ui.tap_key(key(Named::Tab));
    ui.at(600);
    ui.tap_key(key(Named::Enter));
    assert_eq!(ui.messages.last(), Some(&Msg::Action));
}

#[test]
fn clicking_a_suggestion_replaces_the_query_without_submitting() {
    let mut ui = Harness::new(completion("os"), Size::new(320., 340.), Theme::light());
    ui.at(0);
    ui.frame();
    click(&mut ui, (80., 32.));
    ui.at(20);
    ui.at(520);
    ui.click("Oslo");
    assert_eq!(ui.messages, [Msg::Input("Oslo".into())]);
}

#[test]
fn editor_wraps_grows_caps_and_publishes_native_actions() {
    let mut content = text_editor::Content::with_text("A");
    for (lines, minimum, maximum) in [(2..=4, 80., 128.), (3..=3, 104., 104.)] {
        let mut ui = view(
            text_area("Notes", &content)
                .lines(lines.clone())
                .recipe(Recipe::Expressive)
                .character_counter(12)
                .on_action(Msg::Edit),
        );
        assert_eq!(targets(&mut ui)[0].height, minimum);
        ui.tap_key(key(Named::Tab));
        ui.tap_key(key(Named::Enter));
        assert!(matches!(
            ui.messages.last(),
            Some(Msg::Edit(text_editor::Action::Edit(
                text_editor::Edit::Enter
            )))
        ));
        let long = text_editor::Content::with_text(&"Wrapped words ".repeat(48));
        let mut large = view(
            text_area("Notes", &long)
                .recipe(Recipe::Expressive)
                .lines(lines)
                .on_action(Msg::Edit),
        );
        assert_eq!(targets(&mut large)[0].height, maximum);
    }
    let actions = {
        let mut ui = view(text_area("Notes", &content).on_action(Msg::Edit));
        ui.tap_key(key(Named::Tab));
        ui.tap_key(key(character("z")).text("z"));
        ui.messages
    };
    for action in actions {
        if let Msg::Edit(action) = action {
            content.perform(action);
        }
    }
    assert!(content.text().contains('z'));
    let mut ui = view(
        text_area("Notes", &content)
            .disabled(true)
            .on_action(Msg::Edit),
    );
    assert!(targets(&mut ui).is_empty());
}

#[test]
fn selectable_chips_separate_touch_keyboard_and_secondary_actions() {
    for filter in [false, true] {
        let chip = if filter {
            filter_chip("Design", true).on_dropdown(Msg::Secondary)
        } else {
            input_chip("Design")
                .avatar(icon::Icon)
                .on_remove(Msg::Secondary)
        };
        let mut ui = view(
            chip.recipe(Recipe::Expressive)
                .on_press(Msg::Action)
                .target_size(TargetSize::Touch),
        );
        let b = targets(&mut ui);
        assert_eq!(b.len(), 2);
        assert!(b.iter().all(|r| r.width >= 48. && r.height >= 48.));
        assert_eq!(b[0].x + b[0].width, b[1].x);
        click(&mut ui, (b[0].x + 1., 1.));
        click(&mut ui, (b[1].x + 1., 1.));
        ui.tap_key(key(Named::Tab));
        ui.tap_key(key(Named::Enter));
        ui.tap_key(key(Named::Tab));
        ui.tap_key(key(Named::Space));
        assert_eq!(
            ui.messages,
            [Msg::Action, Msg::Secondary, Msg::Action, Msg::Secondary]
        );
    }
}

#[test]
fn expressive_filter_measurements_and_reversible_selection() {
    let controls = Theme::light().widgets().recipe(Recipe::Expressive);
    let chip = |selected| controls.filter_chip("Open", selected).on_press(Msg::Action);
    let mut ui = view(chip(false));
    let x = ui.find("Open").x;
    assert_eq!(x, 16.);
    assert_eq!(targets(&mut ui)[0].height, 32.);
    ui.rebuild(focus::scope(chip(true)));
    assert_eq!(ui.find("Open").x, 30.);
    let with_icon = |selected| focus::scope(chip(selected).leading(icon::add()));
    let mut ui = Harness::new(
        with_icon(false),
        Size::new(188., 60.),
        Theme::light().expressive(),
    );
    ui.at(0);
    let idle = ui.frame();
    ui.rebuild(with_icon(true));
    ui.at(1);
    ui.at(45);
    assert!(ui.frame() != idle);
    ui.rebuild(with_icon(false));
    ui.at(46);
    ui.at(1400);
    assert_eq!(ui.at(1500), window::RedrawRequest::Wait);
    assert!(ui.frame() == idle);
}

#[test]
fn clearing_returns_keyboard_focus_to_the_native_editor() {
    let field = |value: &str| {
        focus::scope(
            text_field("Note", value)
                .recipe(Recipe::Expressive)
                .on_input(Msg::Input),
        )
    };
    let mut ui = Harness::new(field("Original"), Size::new(284., 90.), Theme::light());
    ui.tap_key(key(Named::Tab));
    ui.tap_key(key(Named::Tab));
    ui.tap_key(key(Named::Enter));
    assert_eq!(ui.messages, [Msg::Input(String::new())]);
    ui.rebuild(field(""));
    ui.tap_key(key(character("x")).text("x"));
    assert_eq!(ui.messages.last(), Some(&Msg::Input("x".into())));
}

#[test]
fn suggestion_input_preserves_home_ime_and_an_outside_click() {
    let mut ui = Harness::new(
        completion("os"),
        Size::new(320., 340.),
        Theme::light().reduced_motion(true),
    );
    ui.at(0);
    ui.frame();
    ui.tap_key(key(Named::Tab));
    ui.at(80);
    ui.tap_key(key(Named::Home));
    ui.event(Event::InputMethod(input_method::Event::Commit("B".into())));
    assert_eq!(ui.messages, [Msg::Input("Bos".into())]);
    ui.rebuild(completion("Bos"));
    ui.at(160);
    click(&mut ui, (290., 290.));
    ui.at(400);
    ui.tap_key(key(Named::Enter));
    assert_eq!(ui.messages.len(), 1);
}

#[test]
fn no_suggestions_or_selection_actions_survive_becoming_disabled() {
    let mut ui = Harness::new(completion(""), Size::new(320., 340.), Theme::light());
    ui.tap_key(key(Named::Tab));
    ui.at(80);
    ui.tap_key(key(Named::ArrowDown));
    ui.event(key(Named::Enter).press());
    ui.rebuild(focus::scope(widget::column![
        text_field("City", "")
            .suggestions(["Austin"])
            .disabled(true)
            .on_input(Msg::Input)
    ]));
    ui.event(key(Named::Enter).release());
    assert!(ui.messages.is_empty());
    assert!(targets(&mut ui).is_empty());
}

#[test]
fn suggestions_stay_closed_during_ime_composition() {
    let mut ui = Harness::new(
        completion("B"),
        Size::new(320., 340.),
        Theme::light().reduced_motion(true),
    );
    ui.at(0);
    let closed = ui.frame().crop(0, 215, 600, 220);
    ui.tap_key(key(Named::Tab));
    ui.at(100);
    assert!(ui.frame().crop(0, 215, 600, 220) != closed);
    ui.event(Event::InputMethod(input_method::Event::Preedit(
        "e".into(),
        None,
    )));
    ui.at(200);
    ui.tap_key(key(Named::ArrowDown));
    ui.at(300);
    assert!(ui.frame().crop(0, 215, 600, 220) == closed);
    ui.event(Event::InputMethod(input_method::Event::Commit("e".into())));
    assert_eq!(ui.messages, [Msg::Input("Be".into())]);
    ui.rebuild(completion("Be"));
    ui.at(400);
    ui.tap_key(key(Named::ArrowDown));
    ui.tap_key(key(Named::Enter));
    assert_eq!(ui.messages.last(), Some(&Msg::Input("Berlin".into())));
}

#[test]
fn suggestions_cancel_pending_selection_on_replacement_and_secure_entry() {
    let field = |city: &'static str, secure| {
        focus::scope(
            text_field("City", "")
                .suggestions([city])
                .secure(secure)
                .on_input(Msg::Input)
                .on_submit(Msg::Submit),
        )
    };
    let mut ui = Harness::new(field("Paris", false), Size::new(320., 240.), Theme::light());
    ui.at(0);
    ui.frame();
    ui.tap_key(key(Named::Tab));
    ui.at(40);
    ui.tap_key(key(Named::ArrowDown));
    ui.event(key(Named::Enter).press());
    ui.rebuild(field("Prague", false));
    ui.event(key(Named::Enter).release());
    assert!(ui.messages.is_empty());
    ui.tap_key(key(Named::ArrowDown));
    ui.rebuild(field("Private", true));
    ui.at(140);
    ui.tap_key(key(Named::ArrowDown));
    ui.tap_key(key(Named::Enter));
    assert_eq!(ui.messages, [Msg::Submit]);
}

#[test]
fn suggestions_reveal_keyboard_choices_in_a_scrolled_popup() {
    let mut ui = view(
        text_field("City", "")
            .suggestions((1..=20).map(|i| format!("City {i}")))
            .on_input(Msg::Input),
    );
    ui.at(0);
    ui.frame();
    ui.tap_key(key(Named::Tab));
    ui.at(50);
    ui.tap_key(key(Named::ArrowUp));
    ui.at(500);
    ui.click("City 20");
    assert_eq!(ui.messages, [Msg::Input("City 20".into())]);
}

#[test]
fn input_chip_delete_and_backspace_remove_from_either_target() {
    for key_name in [Named::Delete, Named::Backspace] {
        for secondary in [false, true] {
            let mut ui = view(
                input_chip("Avery")
                    .recipe(Recipe::Expressive)
                    .on_press(Msg::Action)
                    .on_remove(Msg::Secondary),
            );
            ui.tap_key(key(Named::Tab));
            if secondary {
                ui.tap_key(key(Named::Tab));
            }
            ui.tap_key(key(key_name).modifiers(Modifiers::SHIFT));
            assert!(ui.messages.is_empty());
            ui.tap_key(key(key_name));
            assert_eq!(ui.messages, [Msg::Secondary]);
        }
        let mut ui = view(
            filter_chip("Shared", false)
                .recipe(Recipe::Expressive)
                .on_press(Msg::Action)
                .on_dropdown(Msg::Secondary),
        );
        ui.tap_key(key(Named::Tab));
        ui.tap_key(key(key_name));
        assert!(ui.messages.is_empty());
    }
}

#[test]
fn factory_chip_and_select_overrides_are_local() {
    let controls = Theme::light().widgets().recipe(Recipe::Expressive);
    let original = view(select("City", options(), Some(1)).on_select(Msg::Choose)).frame();
    assert!(
        original
            == view(
                controls
                    .select("City", options(), Some(1))
                    .recipe(Recipe::Baseline)
                    .on_select(Msg::Choose)
            )
            .frame()
    );
    let chip = || controls.input_chip("Person").on_press(Msg::Action);
    let original = view(input_chip("Person").on_press(Msg::Action)).frame();
    assert!(view(chip().recipe(Recipe::Baseline)).frame() == original);
    assert!(view(chip()).frame() != original);
    for first in [true, false] {
        let field = text_field("Value", "Input").on_input(Msg::Input);
        let field = if first {
            field
                .recipe(Recipe::Expressive)
                .trailing_action(icon::add(), Msg::Secondary)
        } else {
            field
                .trailing_action(icon::add(), Msg::Secondary)
                .recipe(Recipe::Expressive)
        };
        let mut ui = view(field);
        let r = targets(&mut ui)[1];
        assert_eq!(
            (r.size(), r.center()),
            (Size::new(48., 48.), Point::new(292., 28.))
        );
    }
}

#[test]
#[ignore = "reference suite; run with --ignored"]
fn visual_references_expressive_fields() {
    for dark in [false, true] {
        let case = themed_name("expressive-fields", dark);
        let t = theme(dark);
        let controls = t.widgets().recipe(Recipe::Expressive);
        for variant in [TextFieldVariant::Filled, TextFieldVariant::Outlined] {
            let id = if variant == TextFieldVariant::Filled {
                "filled"
            } else {
                "outlined"
            };
            let field = |value: &str| {
                controls
                    .text_field("Project name", value)
                    .variant(variant)
                    .on_input(Msg::Input)
            };
            let fields = widget::column![
                field("").leading(icon::Icon),
                field("Riverside")
                    .leading(icon::Icon)
                    .character_counter(24)
                    .supporting_text("Visible to everyone"),
                field("Riverside").error("Choose a different project name"),
                controls
                    .text_field("Cost", "320")
                    .variant(variant)
                    .prefix("$")
                    .suffix("USD")
                    .read_only(true)
                    .supporting_text("Read only"),
                controls
                    .select("Team", options(), Some(1))
                    .variant(variant)
                    .width(288.)
                    .on_select(Msg::Choose),
                field("Archived").disabled(true).leading(icon::Icon)
            ]
            .spacing(16);
            let mut ui = Harness::new(
                widget::container(fields).padding(16),
                Size::new(320., 496.),
                t.clone(),
            );
            ui.capture_at(0, &format!("{case}/{id}"));
            ui.move_to((64., 35.));
            ui.capture_at(250, &format!("{case}/{id}-hover"));
        }

        let content = text_editor::Content::with_text(
            "Invite the design team to review the draft.\nSend comments by Friday.",
        );
        let mut large = t.clone();
        large.typography = large.typography.scaled(1.5);
        let editors = large.widgets().recipe(Recipe::Expressive);
        let panel = widget::column![
            editors
                .text_field("Project", "Riverside")
                .on_input(Msg::Input)
                .supporting_text("This is how others will see your project")
                .character_counter(20),
            editors
                .text_area("Review notes", &content)
                .variant(TextFieldVariant::Filled)
                .lines(2..=5)
                .character_counter(120)
                .on_action(Msg::Edit),
        ]
        .spacing(20);
        let mut ui = Harness::new(
            widget::container(panel).padding(16),
            Size::new(424., 412.),
            large,
        );
        ui.capture_at(0, &format!("{case}/scaled"));

        let mut ui = Harness::new(completion("os"), Size::new(320., 296.), t.clone());
        ui.at(0);
        ui.frame();
        ui.tap_key(key(Named::Tab));
        ui.at(10);
        // Select the query to remove the native wall-clock caret from the image.
        shortcut(&mut ui, "a", &mut Clipboard::default());
        ui.tap_key(key(Named::ArrowDown));
        ui.capture_at(550, &format!("{case}/suggestions"));

        let choice = controls
            .select("Team", options(), Some(1))
            .width(288.)
            .on_select(Msg::Choose);
        let mut ui = Harness::new(
            focus::scope(widget::container(choice).padding(16)),
            Size::new(320., 300.),
            t.clone(),
        );
        ui.at(0);
        ui.frame();
        ui.tap_key(key(Named::Tab));
        ui.capture_at(450, &format!("{case}/select-focus"));
        ui.tap_key(key(Named::ArrowDown));
        ui.at(460);
        ui.capture_at(1050, &format!("{case}/select-open"));

        let chips = widget::column![
            widget::row![
                controls.filter_chip("Filter", false).on_press(Msg::Action),
                controls.filter_chip("Selected", true).on_press(Msg::Action),
                controls
                    .filter_chip("More", true)
                    .dropdown(true)
                    .on_press(Msg::Action)
            ]
            .spacing(12),
            widget::row![
                controls
                    .filter_chip("Recent", false)
                    .leading(icon::add())
                    .elevated(true)
                    .on_press(Msg::Action),
                controls.filter_chip("Inactive", false),
                controls.filter_chip("Disabled", true)
            ]
            .spacing(12),
            widget::row![
                controls
                    .input_chip("Design")
                    .on_press(Msg::Action)
                    .on_remove(Msg::Secondary),
                controls
                    .input_chip("Studio")
                    .selected(true)
                    .on_press(Msg::Action)
                    .on_remove(Msg::Secondary),
            ]
            .spacing(12),
            widget::row![
                controls
                    .input_chip("Alex")
                    .avatar(icon::Icon)
                    .on_press(Msg::Action)
                    .on_remove(Msg::Secondary),
                controls
                    .input_chip("Sam")
                    .avatar(icon::Icon)
                    .selected(true)
                    .on_press(Msg::Action)
                    .on_remove(Msg::Secondary),
            ]
            .spacing(12),
            controls
                .filter_chip("Sort by date", true)
                .target_size(TargetSize::Touch)
                .on_dropdown(Msg::Secondary)
                .on_press(Msg::Action),
        ]
        .spacing(16);
        let mut ui = Harness::new(
            focus::scope(widget::container(chips).padding(16)),
            Size::new(392., 272.),
            t.clone(),
        );
        ui.capture_at(0, &format!("{case}/chips"));
        ui.tap_key(key(Named::Tab).modifiers(Modifiers::SHIFT));
        ui.capture_at(500, &format!("{case}/chip-action"));
        let filter = |selected| {
            controls
                .filter_chip("Favorites", selected)
                .leading(icon::Icon)
                .on_press(Msg::Action)
        };
        let mut ui = Harness::new(filter(false), Size::new(144., 48.), t);
        ui.at(0);
        ui.frame();
        ui.rebuild(filter(true));
        ui.at(1);
        ui.capture_at(64, &format!("{case}/selecting-filter"));
        ui.capture_at(700, &format!("{case}/selected-filter"));
    }
}
