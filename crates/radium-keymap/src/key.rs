use vstd::prelude::*;

#[cfg(test)]
mod tests;

verus! {

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[allow(clippy::struct_excessive_bools, reason = "the four modifier keys are independent")]
pub struct Modifiers {
    pub control: bool,
    pub meta: bool,
    pub shift: bool,
    pub super_key: bool,
}

impl Modifiers {
    pub const NONE: Modifiers = Modifiers {
        control: false,
        meta: false,
        shift: false,
        super_key: false,
    };

    pub const CONTROL: Modifiers = Modifiers {
        control: true,
        meta: false,
        shift: false,
        super_key: false,
    };

    pub const META: Modifiers = Modifiers {
        control: false,
        meta: true,
        shift: false,
        super_key: false,
    };

    pub const SHIFT: Modifiers = Modifiers {
        control: false,
        meta: false,
        shift: true,
        super_key: false,
    };

    pub const SUPER: Modifiers = Modifiers {
        control: false,
        meta: false,
        shift: false,
        super_key: true,
    };

    #[must_use]
    pub fn with(self, other: Modifiers) -> Modifiers {
        Modifiers {
            control: self.control || other.control,
            meta: self.meta || other.meta,
            shift: self.shift || other.shift,
            super_key: self.super_key || other.super_key,
        }
    }

    #[must_use]
    pub fn has(self, other: Modifiers) -> bool {
        (self.control || !other.control) && (self.meta || !other.meta) && (self.shift
            || !other.shift) && (self.super_key || !other.super_key)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NamedKey {
    Return,
    Tab,
    Escape,
    Space,
    Backspace,
    Delete,
    Insert,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    PageUp,
    PageDown,
}

impl NamedKey {
    pub const ALL: [NamedKey; 15] = [
        NamedKey::Return,
        NamedKey::Tab,
        NamedKey::Escape,
        NamedKey::Space,
        NamedKey::Backspace,
        NamedKey::Delete,
        NamedKey::Insert,
        NamedKey::Left,
        NamedKey::Right,
        NamedKey::Up,
        NamedKey::Down,
        NamedKey::Home,
        NamedKey::End,
        NamedKey::PageUp,
        NamedKey::PageDown,
    ];
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum KeyCode {
    Char(char),
    Named(NamedKey),
    Function(u8),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Key {
    modifiers: Modifiers,
    code: KeyCode,
}

impl Key {
    #[must_use]
    pub fn new(modifiers: Modifiers, code: KeyCode) -> Key {
        Key { modifiers, code }
    }

    #[must_use]
    pub fn plain(code: KeyCode) -> Key {
        Key { modifiers: Modifiers::NONE, code }
    }

    #[must_use]
    pub fn modifiers(&self) -> Modifiers {
        self.modifiers
    }

    #[must_use]
    pub fn code(&self) -> KeyCode {
        self.code
    }
}

fn same_named(left: NamedKey, right: NamedKey) -> (result: bool)
    ensures
        result == (left == right),
{
    matches!(
        (left, right),
        (NamedKey::Return, NamedKey::Return) | (NamedKey::Tab, NamedKey::Tab) | (
            NamedKey::Escape,
            NamedKey::Escape,
        ) | (NamedKey::Space, NamedKey::Space) | (NamedKey::Backspace, NamedKey::Backspace) | (
            NamedKey::Delete,
            NamedKey::Delete,
        ) | (NamedKey::Insert, NamedKey::Insert) | (NamedKey::Left, NamedKey::Left) | (
            NamedKey::Right,
            NamedKey::Right,
        ) | (NamedKey::Up, NamedKey::Up) | (NamedKey::Down, NamedKey::Down) | (
            NamedKey::Home,
            NamedKey::Home,
        ) | (NamedKey::End, NamedKey::End) | (NamedKey::PageUp, NamedKey::PageUp) | (
            NamedKey::PageDown,
            NamedKey::PageDown,
        )
    )
}

fn same_code(left: KeyCode, right: KeyCode) -> (result: bool)
    ensures
        result == (left == right),
{
    match (left, right) {
        (KeyCode::Char(left), KeyCode::Char(right)) => left == right,
        (KeyCode::Named(left), KeyCode::Named(right)) => same_named(left, right),
        (KeyCode::Function(left), KeyCode::Function(right)) => left == right,
        _ => false,
    }
}

#[must_use]
pub fn same_key(left: Key, right: Key) -> (result: bool)
    ensures
        result == (left == right),
{
    let (one, two) = (left.modifiers, right.modifiers);
    one.control == two.control && one.meta == two.meta && one.shift == two.shift && one.super_key
        == two.super_key && same_code(left.code, right.code)
}

}
