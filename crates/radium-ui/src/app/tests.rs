use iced::keyboard::key::{Code, Physical};
use iced::keyboard::{Event, Key as IcedKey, Location, Modifiers as IcedModifiers};
use radium_keymap::key::{Key, KeyCode, Modifiers};

use iced::Background;
use radium_command::command::Command;

use super::view::{backdrop, chosen, surface};
use super::{App, Message, refusal};
use crate::strings::{Text, english};
use crate::tokens::{BACKGROUND, SURFACE};

fn typed(app: &mut App, text: &str) {
    for letter in text.chars() {
        app.press(Key::plain(KeyCode::Char(letter)));
    }
}

fn control(letter: char) -> Key {
    Key::new(Modifiers::CONTROL, KeyCode::Char(letter))
}

#[test]
fn starts_with_the_scratch_buffer() {
    let app = App::new();
    assert_eq!(app.text(), english(Text::ScratchText));
    assert_eq!(app.echo(), "");
    assert_eq!(app.title(), "*scratch* - radium");
    assert_eq!(app.mode_line(), "--  *scratch*   (1,0)   R");
}

#[test]
fn starts_on_the_disk_with_the_scratch_buffer() {
    let app = App::on_disk(std::path::PathBuf::new());
    assert_eq!(app.title(), "*scratch* - radium");
}

#[test]
fn edits_the_buffer_with_keys() {
    let mut app = App::new();
    app.press(Key::new(Modifiers::META, KeyCode::Char('>')));
    typed(&mut app, "x <- 1");
    assert!(app.text().ends_with("x <- 1"));
    app.press(control('a'));
    app.press(control('k'));
    assert!(!app.text().ends_with("x <- 1"));
    app.press(control('y'));
    assert!(app.text().ends_with("x <- 1"));
}

#[test]
fn tells_about_prefixes_and_undefined_keys() {
    let mut app = App::new();
    app.press(control('x'));
    assert_eq!(app.echo(), "C-x-");
    app.press(control('q'));
    assert_eq!(app.echo(), "C-x C-q is undefined");
    app.press(control('x'));
    app.press(Key::plain(KeyCode::Char('o')));
    assert_eq!(app.echo(), "other-window is not available yet");
    app.press(Key::new(Modifiers::META, KeyCode::Char('>')));
    app.press(control('b'));
    assert_eq!(app.echo(), "");
    app.press(Key::new(Modifiers::META, KeyCode::Char('<')));
    app.press(control('b'));
    assert_eq!(app.echo(), "Beginning of buffer");
}

#[test]
fn shows_the_line_and_column_of_the_point() {
    let mut app = App::new();
    app.press(Key::new(Modifiers::META, KeyCode::Char('>')));
    typed(&mut app, "ab");
    let lines = app.text().lines().count();
    assert_eq!(app.mode_line(), format!("**  *scratch*   ({lines},2)   R"));
}

#[test]
fn takes_key_messages() {
    let mut app = App::new();
    let event = Event::KeyPressed {
        key: IcedKey::Character("x".into()),
        modified_key: IcedKey::Character("x".into()),
        physical_key: Physical::Code(Code::KeyX),
        location: Location::Standard,
        modifiers: IcedModifiers::CTRL,
        text: None,
        repeat: false,
    };
    let _task = app.update(Message::Key(event));
    assert_eq!(app.echo(), "C-x-");
    let _task = app.update(Message::Key(
        Event::ModifiersChanged(IcedModifiers::empty()),
    ));
    assert_eq!(app.echo(), "C-x-");
}

#[test]
fn builds_the_view_and_the_theme() {
    let app = App::new();
    let _element = app.view();
    let _subscription = app.subscription();
    assert_eq!(app.theme().palette().primary, crate::tokens::ACCENT);
}

#[test]
fn names_each_refusal() {
    let pairs = [
        (Command::BackwardChar, Text::BeginningOfBuffer),
        (Command::PreviousLine, Text::BeginningOfBuffer),
        (Command::ForwardChar, Text::EndOfBuffer),
        (Command::NextLine, Text::EndOfBuffer),
        (Command::KillRegion, Text::NoMark),
        (Command::ExchangePointAndMark, Text::NoMark),
        (Command::Yank, Text::EmptyKillRing),
        (Command::YankPop, Text::NotYank),
        (Command::Undo, Text::NoUndo),
        (Command::UndoRedo, Text::NoRedo),
        (Command::DeleteChar, Text::Refused),
    ];
    for (command, text) in pairs {
        assert_eq!(refusal(command), text, "{command:?}");
    }
}

#[test]
fn tells_about_a_quit_and_a_refused_yank() {
    let mut app = App::default();
    app.press(control('g'));
    assert_eq!(app.echo(), "Quit");
    app.press(control('y'));
    assert_eq!(app.echo(), "Kill ring is empty");
}

#[test]
fn paints_the_surfaces_with_the_tokens() {
    let theme = App::new().theme();
    assert_eq!(surface(&theme).background, Some(Background::Color(SURFACE)));
    assert_eq!(
        backdrop(&theme).background,
        Some(Background::Color(BACKGROUND))
    );
    assert_eq!(chosen(&theme).text_color, Some(crate::tokens::ACCENT));
}
