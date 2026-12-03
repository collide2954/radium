use iced::keyboard::key::{Code, Named, Physical};
use iced::keyboard::{Event, Key as IcedKey, Location, Modifiers as IcedModifiers};
use radium_keymap::key::{Key, KeyCode, Modifiers, NamedKey};

use super::translate;

fn press(key: IcedKey, modified: IcedKey, modifiers: IcedModifiers) -> Event {
    Event::KeyPressed {
        key,
        modified_key: modified,
        physical_key: Physical::Code(Code::KeyA),
        location: Location::Standard,
        modifiers,
        text: None,
        repeat: false,
    }
}

fn character(text: &str) -> IcedKey {
    IcedKey::Character(text.into())
}

#[test]
fn translates_characters_with_control_and_alt() {
    let event = press(character("x"), character("x"), IcedModifiers::CTRL);
    assert_eq!(
        translate(&event),
        Some(Key::new(Modifiers::CONTROL, KeyCode::Char('x')))
    );
    let event = press(
        character(","),
        character("<"),
        IcedModifiers::ALT | IcedModifiers::SHIFT,
    );
    assert_eq!(
        translate(&event),
        Some(Key::new(Modifiers::META, KeyCode::Char('<')))
    );
    let event = press(character("a"), character("A"), IcedModifiers::SHIFT);
    assert_eq!(translate(&event), Some(Key::plain(KeyCode::Char('A'))));
    let event = press(character("q"), character("q"), IcedModifiers::LOGO);
    assert_eq!(
        translate(&event),
        Some(Key::new(Modifiers::SUPER, KeyCode::Char('q')))
    );
}

#[test]
fn translates_named_keys_with_shift() {
    let pairs = [
        (Named::Enter, NamedKey::Return),
        (Named::Tab, NamedKey::Tab),
        (Named::Escape, NamedKey::Escape),
        (Named::Space, NamedKey::Space),
        (Named::Backspace, NamedKey::Backspace),
        (Named::Delete, NamedKey::Delete),
        (Named::Insert, NamedKey::Insert),
        (Named::ArrowLeft, NamedKey::Left),
        (Named::ArrowRight, NamedKey::Right),
        (Named::ArrowUp, NamedKey::Up),
        (Named::ArrowDown, NamedKey::Down),
        (Named::Home, NamedKey::Home),
        (Named::End, NamedKey::End),
        (Named::PageUp, NamedKey::PageUp),
        (Named::PageDown, NamedKey::PageDown),
    ];
    for (named, expected) in pairs {
        let event = press(
            IcedKey::Named(named),
            IcedKey::Named(named),
            IcedModifiers::SHIFT,
        );
        assert_eq!(
            translate(&event),
            Some(Key::new(Modifiers::SHIFT, KeyCode::Named(expected)))
        );
    }
}

#[test]
fn translates_function_keys() {
    let event = press(
        IcedKey::Named(Named::F5),
        IcedKey::Named(Named::F5),
        IcedModifiers::empty(),
    );
    assert_eq!(translate(&event), Some(Key::plain(KeyCode::Function(5))));
    let event = press(
        IcedKey::Named(Named::F24),
        IcedKey::Named(Named::F24),
        IcedModifiers::empty(),
    );
    assert_eq!(translate(&event), Some(Key::plain(KeyCode::Function(24))));
}

#[test]
fn ignores_other_events_and_keys() {
    let event = press(
        IcedKey::Named(Named::Shift),
        IcedKey::Named(Named::Shift),
        IcedModifiers::SHIFT,
    );
    assert_eq!(translate(&event), None);
    let event = press(
        IcedKey::Unidentified,
        IcedKey::Unidentified,
        IcedModifiers::empty(),
    );
    assert_eq!(translate(&event), None);
    let event = press(character("ab"), character("ab"), IcedModifiers::empty());
    assert_eq!(translate(&event), None);
    let event = press(
        character("a"),
        IcedKey::Unidentified,
        IcedModifiers::empty(),
    );
    assert_eq!(translate(&event), None);
    assert_eq!(
        translate(&Event::ModifiersChanged(IcedModifiers::CTRL)),
        None
    );
}

#[test]
fn reads_meta_keys_that_the_option_key_changes() {
    let meta = |letter| Some(Key::new(Modifiers::META, KeyCode::Char(letter)));
    let event = press(character("f"), character("ƒ"), IcedModifiers::ALT);
    assert_eq!(translate(&event), meta('f'));
    let event = press(
        character("5"),
        character("ﬁ"),
        IcedModifiers::ALT | IcedModifiers::SHIFT,
    );
    assert_eq!(translate(&event), meta('%'));
    let event = press(
        character("."),
        character("˘"),
        IcedModifiers::ALT | IcedModifiers::SHIFT,
    );
    assert_eq!(translate(&event), meta('>'));
    let event = press(
        character("x"),
        character("˛"),
        IcedModifiers::ALT | IcedModifiers::SHIFT,
    );
    assert_eq!(translate(&event), meta('X'));
    let event = press(character("e"), IcedKey::Unidentified, IcedModifiers::ALT);
    assert_eq!(translate(&event), meta('e'));
    let event = press(character("é"), character("é"), IcedModifiers::ALT);
    assert_eq!(translate(&event), meta('é'));
    let event = press(
        character("e"),
        IcedKey::Unidentified,
        IcedModifiers::empty(),
    );
    assert_eq!(translate(&event), None);
}
