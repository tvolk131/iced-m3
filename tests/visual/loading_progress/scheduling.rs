use super::{Element, Harness, Theme, circular_progress, linear_progress, loading_indicator};
use iced::{
    Size,
    advanced::widget::operation::scrollable::{RelativeOffset, snap_to},
    widget,
    window::RedrawRequest::{NextFrame, Wait},
};

const SIZE: Size = Size::new(220., 80.);
const INDICATORS: [&str; 5] = [
    "loading",
    "linear",
    "circular",
    "linear wave",
    "circular wave",
];

fn indicator(kind: &str, paused: bool, factory: Option<&Theme>) -> Element<'static, ()> {
    let widgets = factory.map(Theme::widgets);
    if kind == "loading" {
        return widgets
            .map_or_else(loading_indicator, |w| w.loading_indicator())
            .paused(paused)
            .into();
    }
    let progress = if kind.starts_with("linear") {
        widgets.map_or_else(|| linear_progress(0.5), |w| w.linear_progress(0.5))
    } else {
        widgets.map_or_else(|| circular_progress(0.5), |w| w.circular_progress(0.5))
    };
    let wave = kind.ends_with("wave");
    progress
        .indeterminate(!wave)
        .wavy(wave)
        .paused(paused)
        .into()
}

#[test]
fn idle_indicators_wake_on_the_first_redraw_after_a_theme_rebuild() {
    let normal = Theme::light();
    let reduced = normal.clone().reduced_motion(true);
    for factory in [false, true] {
        for kind in INDICATORS {
            let build = |theme: &Theme| indicator(kind, false, factory.then_some(theme));
            let mut ui = Harness::new(build(&reduced), SIZE, reduced.clone());

            // iced_winit synchronizes the theme and rebuilds the view, then
            // updates before drawing. Only follow frames actually requested.
            let stop = if factory { Wait } else { NextFrame };
            let mut time = 0;
            let mut previous = None;
            for idle in [1_041, 5_077, 11_135] {
                if time != 0 {
                    ui.set_theme(reduced.clone());
                    ui.rebuild(build(&reduced));
                }
                assert_eq!(ui.at(time), stop, "{kind} factory={factory}");
                let still = ui.frame();
                if stop == NextFrame {
                    assert_eq!(ui.at(time + 16), Wait, "{kind} did not settle");
                    assert!(still == ui.frame());
                }
                ui.set_theme(normal.clone());
                ui.rebuild(build(&normal));
                time += idle;
                assert_eq!(ui.at(time), NextFrame, "{kind} factory={factory}");
                let start = ui.frame();
                if let Some(last) = previous {
                    assert!(
                        start == last,
                        "{kind} counted time spent with motion disabled"
                    );
                }
                time += 250;
                assert_eq!(ui.at(time), NextFrame);
                let moved = ui.frame();
                assert!(start != moved, "{kind} did not advance");
                previous = Some(moved);
            }
            assert!(ui.messages.is_empty());
        }
    }
}

#[test]
fn reduced_rebuilds_request_at_most_one_follow_up_even_when_draw_is_skipped() {
    for kind in INDICATORS {
        let build = || indicator(kind, false, None);
        let mut ui = Harness::new(build(), SIZE, Theme::light().reduced_motion(true));
        assert_eq!(ui.at(0), NextFrame);
        let still = ui.frame();
        assert_eq!(ui.at(16), Wait);
        ui.frame();

        ui.rebuild(build());
        assert_eq!(ui.at(1_000), NextFrame);
        // iced can repeat the update after a layout invalidation. The last
        // pass for the same timestamp must return the same scheduling request.
        assert_eq!(ui.at(1_000), NextFrame);
        assert!(ui.frame() == still);
        assert_eq!(ui.at(1_016), Wait);
        assert!(ui.frame() == still);

        ui.rebuild(build());
        assert_eq!(ui.at(2_000), NextFrame);
        assert_eq!(ui.at(2_016), Wait);
        assert!(ui.messages.is_empty());
    }
}

#[test]
fn restoring_motion_leaves_paused_and_clipped_indicators_idle_until_revealed() {
    let normal = Theme::light();
    let reduced = normal.clone().reduced_motion(true);
    for factory in [false, true] {
        for kind in INDICATORS {
            let paused = |theme: &Theme| indicator(kind, true, factory.then_some(theme));
            let mut ui = Harness::new(paused(&reduced), SIZE, reduced.clone());
            assert_eq!(ui.at(0), Wait);
            ui.frame();
            ui.set_theme(normal.clone());
            ui.rebuild(paused(&normal));
            assert_eq!(ui.at(5_000), Wait, "{kind} paused");
            ui.frame();

            let scrolled = |theme: &Theme| {
                widget::scrollable(widget::column![
                    indicator(kind, false, factory.then_some(theme)),
                    widget::space().height(300).width(200)
                ])
                .height(80)
                .id("indicators")
            };
            let mut ui = Harness::new(scrolled(&reduced), SIZE, reduced.clone());
            let request = ui.at(0);
            ui.frame();
            if request == NextFrame {
                assert_eq!(ui.at(16), Wait);
                ui.frame();
            }
            let scroll =
                |offset: RelativeOffset| snap_to(widget::Id::new("indicators"), offset.into());
            ui.operate(&mut scroll(RelativeOffset::END));
            assert_eq!(ui.at(100), Wait);
            let hidden = ui.frame();
            ui.set_theme(normal.clone());
            if factory {
                ui.rebuild(scrolled(&normal));
            }
            assert_eq!(ui.at(5_000), Wait, "{kind} clipped");
            assert!(hidden == ui.frame());
            ui.operate(&mut scroll(RelativeOffset::START));
            assert_eq!(ui.at(6_000), NextFrame, "{kind} revealed");
            let start = ui.frame();
            assert_eq!(ui.at(6_250), NextFrame);
            assert!(start != ui.frame());
        }
    }
}

#[test]
fn stationary_progress_does_not_wake_after_a_theme_change() {
    for make in [
        || linear_progress(0.5),
        || linear_progress(1.).wavy(true),
        || circular_progress(0.).wavy(true),
        || circular_progress(0.5).wavy(true).wave_speed(0.),
        || linear_progress(0.5).wavy(true).wave_amplitude(0.),
    ] {
        let mut ui = Harness::<()>::new(make(), SIZE, Theme::light().reduced_motion(true));
        assert_eq!(ui.at(0), Wait);
        let still = ui.frame();
        ui.set_theme(Theme::light());
        ui.rebuild(make());
        assert_eq!(ui.at(5000), Wait);
        assert!(still == ui.frame());
    }
}
