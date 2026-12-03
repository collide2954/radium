use iced::{Size, window};
use radium_keymap::key::{Key, KeyCode, Modifiers, NamedKey};

use iced::mouse::ScrollDelta;

use super::{DEFAULT_ROWS, visible_rows, wheel_lines};
use crate::app::{App, Message};

fn control(letter: char) -> Key {
    Key::new(Modifiers::CONTROL, KeyCode::Char(letter))
}

fn meta(letter: char) -> Key {
    Key::new(Modifiers::META, KeyCode::Char(letter))
}

fn long_scratch(newlines: usize) -> App {
    let mut app = App::new();
    let _task = app.update(Message::Window(window::Event::Resized(Size::new(
        800.0, 432.0,
    ))));
    app.press(meta('>'));
    for _ in 0..newlines {
        app.press(Key::plain(KeyCode::Named(NamedKey::Return)));
    }
    app
}

#[test]
fn counts_the_visible_rows() {
    assert_eq!(visible_rows(None, 0), DEFAULT_ROWS);
    assert_eq!(visible_rows(Some(10.0), 0), 1);
    assert_eq!(visible_rows(Some(432.0), 0), 18);
    assert_eq!(visible_rows(Some(432.0), 10), 9);
}

#[test]
fn follows_the_point_down_the_buffer() {
    let app = long_scratch(30);
    assert_eq!(app.rows(), 18);
    assert_eq!(app.top_line(), 18);
    assert!(app.mode_line().contains("(34,0)"), "{}", app.mode_line());
}

#[test]
fn scrolls_by_screens_and_recenters() {
    let mut app = long_scratch(60);
    app.press(meta('<'));
    assert_eq!(app.top_line(), 0);
    app.press(control('v'));
    assert_eq!(app.top_line(), 16);
    assert!(app.mode_line().contains("(17,0)"), "{}", app.mode_line());
    app.press(meta('v'));
    assert_eq!(app.top_line(), 0);
    assert!(app.mode_line().contains("(17,0)"), "{}", app.mode_line());
    app.press(meta('v'));
    assert_eq!(app.echo(), "Beginning of buffer");
    for _ in 0..3 {
        app.press(control('v'));
    }
    assert_eq!(app.top_line(), 48);
    app.press(control('v'));
    assert_eq!(app.echo(), "End of buffer");
    app.press(control('l'));
    assert_eq!(app.top_line(), 39);
    app.press(control('l'));
    assert_eq!(app.top_line(), 48);
    app.press(control('l'));
    assert_eq!(app.top_line(), 31);
    app.press(control('l'));
    assert_eq!(app.top_line(), 39);
    app.press(control('f'));
    app.press(control('l'));
    assert_eq!(app.top_line(), 40);
}

#[test]
fn moves_the_point_up_when_the_window_scrolls_back() {
    let mut app = long_scratch(60);
    app.press(meta('<'));
    app.press(control('v'));
    app.press(control('v'));
    for _ in 0..17 {
        app.press(control('n'));
    }
    assert!(app.mode_line().contains("(50,0)"), "{}", app.mode_line());
    app.press(meta('v'));
    assert_eq!(app.top_line(), 16);
    assert!(app.mode_line().contains("(34,0)"), "{}", app.mode_line());
}

#[test]
fn takes_the_size_of_a_new_window_and_ignores_other_events() {
    let mut app = App::new();
    let opened = window::Event::Opened {
        position: None,
        size: Size::new(800.0, 432.0),
    };
    let _task = app.update(Message::Window(opened));
    assert_eq!(app.rows(), 18);
    let _task = app.update(Message::Window(window::Event::Focused));
    assert_eq!(app.rows(), 18);
}

#[test]
fn scrolls_with_the_mouse_wheel_and_keeps_the_point_inside() {
    let mut app = long_scratch(60);
    app.press(meta('<'));
    let down = ScrollDelta::Lines { x: 0.0, y: -2.0 };
    let _task = app.update(Message::Wheel(down));
    assert_eq!(app.top_line(), 6);
    assert!(app.mode_line().contains("(7,0)"), "{}", app.mode_line());
    let up = ScrollDelta::Pixels { x: 0.0, y: 40.0 };
    let _task = app.update(Message::Wheel(up));
    assert_eq!(app.top_line(), 4);
    assert_eq!(
        wheel_lines(ScrollDelta::Lines { x: 3.0, y: 0.0 }),
        (false, 0)
    );
}
