use iced::Background;
use iced::widget::button::Status;

use super::{control_style, edges, framed};
use crate::app::App;
use crate::frame::{Control, FrameAction};
use crate::tokens::{DANGER, RAISED};

#[test]
fn colors_the_controls_on_hover() {
    let close = control_style(Control::Close, Status::Hovered);
    assert_eq!(close.background, Some(Background::Color(DANGER)));
    let minimize = control_style(Control::Minimize, Status::Pressed);
    assert_eq!(minimize.background, Some(Background::Color(RAISED)));
    assert_eq!(
        control_style(Control::Maximize, Status::Active).background,
        None
    );
}

#[test]
fn builds_the_title_bar_and_the_edges() {
    let app = App::new();
    let _bar = app.title_bar();
    let _edges = edges();
    let _framed = framed(app.title_bar());
}

#[test]
fn asks_the_window_for_each_frame_action() {
    let mut app = App::new();
    let _task = app.update(crate::app::Message::Frame(FrameAction::Drag));
    assert_eq!(app.echo(), "");
}
