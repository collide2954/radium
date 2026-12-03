use super::{NotationError, describe, read};
use crate::key::{Key, KeyCode, Modifiers, NamedKey};

fn round_trip(text: &str) -> String {
    describe(&read(text).unwrap())
}

#[test]
fn reads_keys_with_modifiers() {
    let keys = read("C-x C-f").unwrap();
    assert_eq!(keys.len(), 2);
    assert_eq!(keys[0], Key::new(Modifiers::CONTROL, KeyCode::Char('x')));
    assert_eq!(keys[1], Key::new(Modifiers::CONTROL, KeyCode::Char('f')));
}

#[test]
fn reads_named_keys() {
    assert_eq!(
        read("RET").unwrap(),
        [Key::plain(KeyCode::Named(NamedKey::Return))]
    );
    assert_eq!(
        read("C-SPC").unwrap(),
        [Key::new(
            Modifiers::CONTROL,
            KeyCode::Named(NamedKey::Space)
        )]
    );
    assert_eq!(read("<f12>").unwrap(), [Key::plain(KeyCode::Function(12))]);
    assert_eq!(
        read("M-<left>").unwrap(),
        [Key::new(Modifiers::META, KeyCode::Named(NamedKey::Left))]
    );
}

#[test]
fn reads_a_dash_and_non_ascii_keys() {
    assert_eq!(
        read("C--").unwrap(),
        [Key::new(Modifiers::CONTROL, KeyCode::Char('-'))]
    );
    assert_eq!(read("-").unwrap(), [Key::plain(KeyCode::Char('-'))]);
    assert_eq!(
        read("M-é").unwrap(),
        [Key::new(Modifiers::META, KeyCode::Char('é'))]
    );
}

#[test]
fn writes_modifiers_in_a_fixed_order() {
    assert_eq!(round_trip("s-S-M-C-x"), "C-M-S-s-x");
    assert_eq!(round_trip("  C-x   u "), "C-x u");
}

#[test]
fn writes_what_it_reads() {
    let mut texts = vec![
        "RET",
        "TAB",
        "ESC",
        "SPC",
        "DEL",
        "<delete>",
        "<insert>",
        "<left>",
        "<right>",
        "<up>",
        "<down>",
        "<home>",
        "<end>",
        "<prior>",
        "<next>",
        "<f1>",
        "<f24>",
        "C-M-<f5>",
        "a",
        "Z",
        "C-/",
        "M-<",
        "C-x C-S-s-é",
    ];
    texts.push("C-M-S-s-RET");
    for text in texts {
        assert_eq!(round_trip(text), text);
    }
}

#[test]
fn rejects_bad_notation() {
    assert_eq!(read(""), Err(NotationError::Empty));
    assert_eq!(read("   "), Err(NotationError::Empty));
    assert_eq!(read("C-"), Err(NotationError::UnknownKey));
    assert_eq!(read("RETURN"), Err(NotationError::UnknownKey));
    assert_eq!(read("<f0>"), Err(NotationError::UnknownKey));
    assert_eq!(read("<f25>"), Err(NotationError::UnknownKey));
    assert_eq!(read("<f1x>"), Err(NotationError::UnknownKey));
    assert_eq!(read("<nothing>"), Err(NotationError::UnknownKey));
    assert_eq!(read("<left"), Err(NotationError::UnknownKey));
    assert_eq!(read("x-a"), Err(NotationError::UnknownKey));
}

#[test]
fn writes_all_function_keys() {
    for number in 1..=24 {
        let text = format!("<f{number}>");
        assert_eq!(round_trip(&text), text);
    }
    assert_eq!(read("<f09>"), Err(NotationError::UnknownKey));
}

#[test]
fn writes_a_space_character_as_spc() {
    assert_eq!(describe(&[Key::plain(KeyCode::Char(' '))]), "SPC");
}
