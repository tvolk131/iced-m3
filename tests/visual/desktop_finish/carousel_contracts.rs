use super::{
    CarouselVariant, Element, Length, Message, Size, Theme, button, carousel, key, lazy_carousel,
    ui, widget,
};
use crate::focus;
use iced::keyboard::{Key, key::Named};

fn pages(index: usize, lazy: bool) -> Element<'static, Message> {
    let page = |i| widget::center(button(format!("Page {i}")).on_press(Message::Action(i))).into();
    let pages = if lazy {
        lazy_carousel(5, index, page)
    } else {
        carousel((0..5).map(page), index)
    };
    focus::scope(
        pages
            .variant(CarouselVariant::FullScreen)
            .on_select(Message::Index),
    )
}

#[test]
fn external_jump_clears_focus_and_enter_only_activates_the_newly_focused_page() {
    for (lazy, jump) in [(false, 4), (true, 1)] {
        let mut view = ui(
            pages(0, lazy),
            Size::new(320., 200.),
            Theme::light().reduced_motion(true),
        );
        view.at(0);
        let idle = view.frame();
        view.tap_key(key(Named::Tab));
        view.tap_key(key(Named::Tab));
        let focused = view.frame();
        assert!(focused != idle);
        view.rebuild(pages(jump, lazy));
        view.at(1);
        view.find(&format!("Page {jump}"));
        let unfocused = view.frame();
        view.tap_key(key(Named::Enter));
        assert!(view.messages.is_empty());
        view.tap_key(key(Named::Tab));
        view.tap_key(key(Named::Tab));
        assert!(view.frame() != unfocused);
        view.tap_key(key(Named::Enter));
        assert_eq!(view.messages, [Message::Action(jump)]);
        view.rebuild(pages(0, lazy));
        view.at(2);
        assert!(
            view.frame() == idle,
            "the original focus ring must not return"
        );
        view.tap_key(key(Named::Enter));
        assert_eq!(view.messages, [Message::Action(jump)]);
        view.tap_key(key(Named::Tab));
        view.tap_key(key(Named::Tab));
        assert!(view.frame() == focused);
        view.tap_key(key(Named::Enter));
        assert_eq!(view.messages, [Message::Action(jump), Message::Action(0)]);
    }
}

#[test]
fn tab_focus_before_the_first_update_does_not_survive_a_round_trip() {
    let mut view = ui(
        pages(0, true),
        Size::new(320., 200.),
        Theme::light().reduced_motion(true),
    );
    let idle = view.frame();
    // The enclosing scope handles Tab via operations without updating children.
    view.event(key(Named::Tab).press());
    view.event(key(Named::Tab).press());
    assert!(view.frame() != idle);
    view.rebuild(pages(1, true));
    view.rebuild(pages(0, true));
    assert!(view.frame() == idle);
    view.tap_key(key(Named::Enter));
    assert!(view.messages.is_empty());
}

#[test]
fn leaving_and_returning_during_a_held_press_cancels_activation() {
    for mouse in [false, true] {
        for (jump, immediate) in [(0, false), (1, false), (1, true)] {
            let mut view = ui(
                pages(0, true),
                Size::new(320., 200.),
                Theme::light().reduced_motion(immediate),
            );
            view.at(0);
            view.frame();
            if mouse {
                view.move_to((160., 100.));
                view.down();
            } else {
                view.tap_key(key(Named::Tab));
                view.tap_key(key(Named::Tab));
                view.event(key(Named::Enter).press());
            }
            view.rebuild(pages(jump, true));
            if !immediate {
                view.at(0);
                view.at(200);
            }
            view.find(&format!("Page {jump}"));
            view.rebuild(pages(0, true));
            if !immediate {
                view.at(200);
                view.at(400);
            }
            if mouse {
                view.up();
            } else {
                view.event(key(Named::Enter).release());
            }
            let expected = if jump == 0 {
                vec![Message::Action(0)]
            } else {
                vec![]
            };
            assert_eq!(
                view.messages, expected,
                "mouse={mouse}, jump={jump}, immediate={immediate}"
            );
        }
    }
}

#[test]
fn switching_motion_uses_the_drawn_mask_for_clicks_and_keyboard_focus() {
    let items = lazy_carousel(10_000, 0, |i| {
        widget::center(
            button(format!("Item {i}"))
                .width(Length::Fill)
                .on_press(Message::Action(i)),
        )
        .into()
    })
    .variant(CarouselVariant::HeroCenter)
    .height(160.);
    let mut view = ui(focus::scope(items), Size::new(420., 160.), Theme::light());
    view.at(0);
    view.frame();
    view.move_to((398., 80.));
    view.down();
    view.up();
    assert_eq!(view.messages, [Message::Action(2)]);
    // With fixed widths the second item's edge replaces the third preview.
    view.set_theme(Theme::light().reduced_motion(true));
    view.frame();
    view.tap_key(key(Named::Enter));
    assert_eq!(view.messages, [Message::Action(2)]);
    view.down();
    view.up();
    view.tap_key(key(Named::Enter));
    assert_eq!(
        view.messages,
        [Message::Action(2), Message::Action(1), Message::Action(1)]
    );
    view.set_theme(Theme::light());
    view.frame();
    view.down();
    view.up();
    assert_eq!(view.messages.last(), Some(&Message::Action(2)));
}

#[test]
fn a_lazy_editor_in_overscan_cannot_receive_text_or_regain_focus_on_return() {
    let editors = |selected| {
        focus::scope(
            lazy_carousel(10000, selected, |i| {
                widget::text_input("Title", "abc")
                    .on_input(move |s| Message::Input(i, s))
                    .into()
            })
            .variant(CarouselVariant::FullScreen),
        )
    };
    let mut view = ui(
        editors(20),
        Size::new(320., 200.),
        Theme::light().reduced_motion(true),
    );
    view.at(0);
    view.frame();
    view.tap_key(key(Named::Tab));
    let letter = key(Key::Character("x".into())).text("x");
    view.tap_key(letter);
    assert_eq!(view.messages, [Message::Input(20, "abcx".into())]);
    view.messages.clear();
    view.rebuild(editors(21));
    view.at(1);
    let type_y = || key(Key::Character("y".into())).text("y");
    view.tap_key(type_y());
    assert!(view.messages.is_empty());
    view.tap_key(key(Named::Tab));
    view.tap_key(type_y());
    assert_eq!(view.messages, [Message::Input(21, "abcy".into())]);
    view.rebuild(editors(20));
    view.at(2);
    view.tap_key(type_y());
    assert_eq!(view.messages.len(), 1);
}

fn tiles(index: usize, variant: CarouselVariant, width: f32) -> Element<'static, Message> {
    carousel(
        (0..10).map(|i| {
            let color = if i % 2 == 0 {
                iced::Color::from_rgb8(40, 80, 200)
            } else {
                iced::Color::from_rgb8(160, 28, 60)
            };
            widget::container(widget::space())
                .width(Length::Fill)
                .height(Length::Fill)
                .style(move |_: &Theme| widget::container::Style::default().background(color))
                .into()
        }),
        index,
    )
    .variant(variant)
    .height(160.)
    .item_width(width)
    .on_select(Message::Index)
    .into()
}

#[test]
fn timed_hero_flicks_move_one_item_in_either_direction_and_keep_edge_selection() {
    for variant in [
        CarouselVariant::Hero,
        CarouselVariant::HeroCenter,
        CarouselVariant::MultiBrowse,
    ] {
        for reduced in [false, true] {
            for (start, direction) in [(0, 1), (4, -1), (4, 1), (9, -1), (0, -1), (9, 1)] {
                let mut view = ui(
                    tiles(start, variant, 280.),
                    Size::new(420., 160.),
                    Theme::light().reduced_motion(reduced),
                );
                view.at(0);
                view.frame();
                let x = if direction > 0 { 380. } else { 40. };
                view.move_to((x, 80.));
                view.down();
                for step in 1..=5 {
                    view.at(step * 23);
                    view.move_to((x - 65. * step as f32 * direction as f32, 80.));
                }
                view.up();
                let [Message::Index(next)] = view.messages.as_slice() else {
                    panic!("expected one selection, got {:?}", view.messages);
                };
                let expected = (start as i32 + direction).clamp(0, 9) as usize;
                if variant == CarouselVariant::MultiBrowse && expected != start {
                    assert!((*next as i32 - start as i32) * direction > 1);
                } else {
                    assert_eq!(
                        *next, expected,
                        "{variant:?}, reduced={reduced}, start={start}"
                    );
                }
            }
        }
    }
}

#[test]
fn reduced_motion_renders_fixed_width_tiles_at_rest_and_during_drag() {
    for (variant, fitted_width) in [
        (CarouselVariant::Hero, 356.),
        (CarouselVariant::HeroCenter, 320.),
        (CarouselVariant::MultiBrowse, 216.),
    ] {
        for (index, start, delta) in [(0, 380., -65.), (9, 40., 65.)] {
            let render = |variant, width, reduced| {
                let mut view = ui(
                    tiles(index, variant, width),
                    Size::new(420., 160.),
                    Theme::light().reduced_motion(reduced),
                );
                view.at(0);
                let mut frames = vec![view.frame_at_scale(1.)];
                view.move_to((start, 80.));
                view.down();
                for step in 1..=3 {
                    view.at(step * 23);
                    view.move_to((start + step as f32 * delta, 80.));
                    frames.push(view.frame_at_scale(1.));
                }
                frames
            };
            let fixed = render(CarouselVariant::Uncontained, fitted_width, true);
            let reduced = render(variant, 216., true);
            let normal = render(variant, 216., false);
            for (step, frame) in reduced.iter().enumerate() {
                assert!(
                    *frame == fixed[step],
                    "{variant:?}, index={index}, step={step}"
                );
            }
            assert!(reduced[0] != reduced[2] && reduced[2] != normal[2]);
        }
    }
}
