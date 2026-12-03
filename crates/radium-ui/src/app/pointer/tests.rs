use iced::Point;
use radium_keymap::key::{Key, KeyCode, Modifiers};

use super::cell_at;
use crate::app::{App, Message};

fn click(app: &mut App, x: f32, y: f32) {
    let _task = app.update(Message::Pointer(Point::new(x, y)));
    let _task = app.update(Message::Click);
}

#[test]
fn finds_the_row_and_the_column_under_the_pointer() {
    assert_eq!(cell_at(Point::new(0.0, 0.0)), (0, 0));
    assert_eq!(cell_at(Point::new(70.0, 31.0)), (1, 7));
    assert_eq!(cell_at(Point::new(12.5, 26.1)), (0, 0));
}

#[test]
fn moves_the_point_to_the_click() {
    let mut app = App::new();
    let _task = app.update(Message::Click);
    assert_eq!(app.current.buffer.point(), 0);
    click(&mut app, 70.0, 31.0);
    let second = app.text().find("# Type").unwrap_or(0);
    assert_eq!(app.current.buffer.point(), second + 7);
    click(&mut app, 900.0, 31.0);
    assert_eq!(
        app.current.buffer.point(),
        app.text().find("file.").unwrap_or(0) + 5
    );
    click(&mut app, 30.0, 500.0);
    assert_eq!(app.current.buffer.point(), app.text().len());
}

#[test]
fn ends_a_search_and_ignores_the_minibuffer() {
    let mut app = App::new();
    app.press(Key::new(Modifiers::CONTROL, KeyCode::Char('s')));
    click(&mut app, 70.0, 31.0);
    assert_eq!(app.search_line(), None);
    app.press(Key::new(Modifiers::META, KeyCode::Char('x')));
    click(&mut app, 8.0, 8.0);
    assert!(app.prompt_line().is_some());
    assert_ne!(app.current.buffer.point(), 0);
}

fn drag(app: &mut App, from: (f32, f32), to: (f32, f32)) {
    click(app, from.0, from.1);
    let _task = app.update(Message::Pointer(Point::new(to.0, to.1)));
    let _task = app.update(Message::Release);
}

#[test]
fn drags_a_region() {
    let mut app = App::new();
    drag(&mut app, (70.0, 31.0), (120.0, 31.0));
    let line = app.text().find("# Type").unwrap_or(0);
    assert_eq!(app.current.buffer.mark(), Some(line + 7));
    assert_eq!(app.current.buffer.point(), line + 13);
    assert!(app.current.buffer.active());
    let _task = app.update(Message::Pointer(Point::new(30.0, 31.0)));
    assert_eq!(app.current.buffer.point(), line + 13);
}

#[test]
fn a_click_without_a_drag_shows_no_region() {
    let mut app = App::new();
    app.press(Key::new(
        Modifiers::CONTROL,
        KeyCode::Named(radium_keymap::key::NamedKey::Space),
    ));
    assert!(app.current.buffer.active());
    click(&mut app, 70.0, 31.0);
    let _task = app.update(Message::Pointer(Point::new(71.0, 32.0)));
    let _task = app.update(Message::Release);
    assert!(!app.current.buffer.active());
    assert_eq!(app.current.buffer.mark(), Some(0));
}

#[test]
fn ends_a_drag_on_a_release_anywhere() {
    let id = iced::window::Id::unique();
    let up = iced::Event::Mouse(iced::mouse::Event::ButtonReleased(
        iced::mouse::Button::Left,
    ));
    let down = iced::Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left));
    assert!(matches!(
        super::released(up, iced::event::Status::Ignored, id),
        Some(Message::Release)
    ));
    assert!(super::released(down, iced::event::Status::Ignored, id).is_none());
}
