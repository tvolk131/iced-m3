//! Single-pointer gestures in controls that can live inside a scrollable.
//! iced translates the cursor into the child's coordinates. The event's raw
//! position stays in window coordinates, even for a touch.
use iced::{Event, Point, mouse, touch};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Pointer {
    Mouse,
    Finger(touch::Finger),
}

pub(crate) enum Phase {
    Start(Point),
    Move(Point),
    End(Point),
    Lost,
}

pub(crate) fn gesture(event: &Event, cursor: mouse::Cursor) -> Option<(Pointer, Phase)> {
    use mouse::Event::*;
    use touch::Event::*;
    let moved = || cursor.land().position().map(Phase::Move);
    let end = || cursor.land().position().map_or(Phase::Lost, Phase::End);
    Some(match *event {
        Event::Mouse(ButtonPressed(mouse::Button::Left)) => {
            (Pointer::Mouse, Phase::Start(cursor.position()?))
        }
        Event::Mouse(CursorMoved { .. }) => (Pointer::Mouse, moved()?),
        Event::Mouse(ButtonReleased(mouse::Button::Left)) => (Pointer::Mouse, end()),
        Event::Mouse(CursorLeft) => (Pointer::Mouse, Phase::Lost),
        Event::Touch(FingerPressed { id, .. }) => {
            (Pointer::Finger(id), Phase::Start(cursor.position()?))
        }
        Event::Touch(FingerMoved { id, .. }) => (Pointer::Finger(id), moved()?),
        Event::Touch(FingerLifted { id, .. }) => (Pointer::Finger(id), end()),
        Event::Touch(FingerLost { id, .. }) => (Pointer::Finger(id), Phase::Lost),
        _ => return None,
    })
}
