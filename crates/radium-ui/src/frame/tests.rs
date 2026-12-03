use iced::Point;
use iced::window::{self, Direction};

use super::{CONTROLS, Control, FrameAction, NATIVE_CONTROLS, settings, strokes, task};

#[test]
fn draws_each_control_inside_its_box() {
    for control in CONTROLS {
        for (from, to) in strokes(control, 16.0) {
            for point in [from, to] {
                assert!((4.0..=12.0).contains(&point.x), "{control:?}");
                assert!((4.0..=12.0).contains(&point.y), "{control:?}");
            }
        }
    }
    assert_eq!(
        strokes(Control::Minimize, 16.0),
        [(Point::new(4.0, 8.0), Point::new(12.0, 8.0))]
    );
    assert_eq!(strokes(Control::Maximize, 16.0).len(), 4);
    assert_eq!(strokes(Control::Close, 16.0).len(), 2);
}

#[test]
fn uses_native_decorations_only_with_native_controls() {
    assert_eq!(settings().decorations, NATIVE_CONTROLS);
}

#[test]
fn makes_a_task_for_each_action() {
    let id = window::Id::unique();
    let actions = [
        FrameAction::Drag,
        FrameAction::ToggleMaximize,
        FrameAction::Press(Control::Minimize),
        FrameAction::Press(Control::Maximize),
        FrameAction::Press(Control::Close),
        FrameAction::Resize(Direction::North),
    ];
    for action in actions {
        let _task: iced::Task<()> = task(id, action);
    }
}
