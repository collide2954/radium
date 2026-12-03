use super::{Key, KeyCode, Modifiers, NamedKey, same_key};

#[test]
fn keeps_the_modifiers_and_the_code() {
    let key = Key::new(Modifiers::CONTROL.with(Modifiers::META), KeyCode::Char('x'));
    assert!(key.modifiers().has(Modifiers::CONTROL));
    assert!(key.modifiers().has(Modifiers::META));
    assert!(!key.modifiers().has(Modifiers::SHIFT));
    assert!(!key.modifiers().has(Modifiers::SUPER));
    assert_eq!(key.code(), KeyCode::Char('x'));
}

#[test]
fn compares_keys() {
    let plain = Key::plain(KeyCode::Named(NamedKey::Return));
    assert!(same_key(
        plain,
        Key::new(Modifiers::NONE, KeyCode::Named(NamedKey::Return))
    ));
    assert!(!same_key(plain, Key::plain(KeyCode::Named(NamedKey::Tab))));
    assert!(!same_key(
        plain,
        Key::new(Modifiers::SHIFT, KeyCode::Named(NamedKey::Return))
    ));
    assert!(!same_key(plain, Key::plain(KeyCode::Char('a'))));
    assert!(!same_key(
        Key::plain(KeyCode::Function(1)),
        Key::plain(KeyCode::Function(2))
    ));
    assert!(same_key(
        Key::plain(KeyCode::Function(3)),
        Key::plain(KeyCode::Function(3))
    ));
}

#[test]
fn compares_all_named_keys() {
    for (index, left) in NamedKey::ALL.iter().enumerate() {
        for (other, right) in NamedKey::ALL.iter().enumerate() {
            let same = same_key(
                Key::plain(KeyCode::Named(*left)),
                Key::plain(KeyCode::Named(*right)),
            );
            assert_eq!(same, index == other);
        }
    }
}
