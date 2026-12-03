use iced::keyboard::key::Named;
use iced::keyboard::{Event, Key as IcedKey};
use radium_keymap::key::{Key, KeyCode, Modifiers, NamedKey};

#[cfg(test)]
mod tests;

const FUNCTION_KEYS: [Named; 24] = [
    Named::F1,
    Named::F2,
    Named::F3,
    Named::F4,
    Named::F5,
    Named::F6,
    Named::F7,
    Named::F8,
    Named::F9,
    Named::F10,
    Named::F11,
    Named::F12,
    Named::F13,
    Named::F14,
    Named::F15,
    Named::F16,
    Named::F17,
    Named::F18,
    Named::F19,
    Named::F20,
    Named::F21,
    Named::F22,
    Named::F23,
    Named::F24,
];

fn named_key(named: Named) -> Option<NamedKey> {
    let key = match named {
        Named::Enter => NamedKey::Return,
        Named::Tab => NamedKey::Tab,
        Named::Escape => NamedKey::Escape,
        Named::Space => NamedKey::Space,
        Named::Backspace => NamedKey::Backspace,
        Named::Delete => NamedKey::Delete,
        Named::Insert => NamedKey::Insert,
        Named::ArrowLeft => NamedKey::Left,
        Named::ArrowRight => NamedKey::Right,
        Named::ArrowUp => NamedKey::Up,
        Named::ArrowDown => NamedKey::Down,
        Named::Home => NamedKey::Home,
        Named::End => NamedKey::End,
        Named::PageUp => NamedKey::PageUp,
        Named::PageDown => NamedKey::PageDown,
        _ => return None,
    };
    Some(key)
}

fn named_code(named: Named) -> Option<KeyCode> {
    if let Some(key) = named_key(named) {
        return Some(KeyCode::Named(key));
    }
    let index = FUNCTION_KEYS
        .iter()
        .position(|function| *function == named)?;
    u8::try_from(index + 1).ok().map(KeyCode::Function)
}

fn single(text: &str) -> Option<char> {
    let mut chars = text.chars();
    let first = chars.next()?;
    if chars.next().is_some() {
        None
    } else {
        Some(first)
    }
}

const SHIFTED: [(char, char); 21] = [
    ('1', '!'),
    ('2', '@'),
    ('3', '#'),
    ('4', '$'),
    ('5', '%'),
    ('6', '^'),
    ('7', '&'),
    ('8', '*'),
    ('9', '('),
    ('0', ')'),
    ('-', '_'),
    ('=', '+'),
    ('[', '{'),
    (']', '}'),
    ('\\', '|'),
    (';', ':'),
    ('\'', '"'),
    (',', '<'),
    ('.', '>'),
    ('/', '?'),
    ('`', '~'),
];

fn shifted(letter: char) -> char {
    if letter.is_ascii_lowercase() {
        return letter.to_ascii_uppercase();
    }
    SHIFTED
        .iter()
        .find(|(base, _)| *base == letter)
        .map_or(letter, |(_, upper)| *upper)
}

fn meta_char(base: &str, modified: &IcedKey, shift: bool) -> Option<char> {
    let letter = single(base);
    let changed = match modified {
        IcedKey::Character(text) => single(text),
        _ => None,
    };
    match (letter, changed) {
        (_, Some(changed)) if changed.is_ascii() => Some(changed),
        (Some(letter), _) if letter.is_ascii() => {
            Some(if shift { shifted(letter) } else { letter })
        }
        (letter, changed) => changed.or(letter),
    }
}

#[must_use]
pub fn translate(event: &Event) -> Option<Key> {
    let Event::KeyPressed {
        key,
        modified_key,
        modifiers,
        ..
    } = event
    else {
        return None;
    };
    let mut chosen = Modifiers {
        control: modifiers.control(),
        meta: modifiers.alt(),
        shift: false,
        super_key: modifiers.logo(),
    };
    let code = match (key, modified_key) {
        (IcedKey::Named(named), _) => {
            chosen.shift = modifiers.shift();
            named_code(*named)?
        }
        (IcedKey::Character(base), modified) if chosen.meta => {
            KeyCode::Char(meta_char(base, modified, modifiers.shift())?)
        }
        (IcedKey::Character(_), IcedKey::Character(text)) => KeyCode::Char(single(text)?),
        _ => return None,
    };
    Some(Key::new(chosen, code))
}
