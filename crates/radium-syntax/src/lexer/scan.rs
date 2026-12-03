use vstd::prelude::*;

verus! {

pub open spec fn starts_inside(bytes: Seq<u8>, at: int) -> bool {
    0 <= at < bytes.len() <= usize::MAX
}

#[derive(Clone, Copy)]
pub enum Class {
    Space,
    Digit,
    Hex,
    Name,
}

pub open spec fn spec_in_class(class: Class, byte: u8) -> bool {
    match class {
        Class::Space => byte == 32u8 || byte == 9u8 || byte == 13u8 || byte == 12u8,
        Class::Digit => 48u8 <= byte <= 57u8,
        Class::Hex => (48u8 <= byte <= 57u8) || (97u8 <= byte <= 102u8) || (65u8 <= byte <= 70u8),
        Class::Name => (97u8 <= byte <= 122u8) || (65u8 <= byte <= 90u8) || (48u8 <= byte <= 57u8)
            || byte == 46u8 || byte == 95u8 || byte >= 128u8,
    }
}

#[allow(clippy::manual_is_ascii_check, reason = "Verus has no specification for u8::is_ascii_digit")]
pub fn in_class(class: Class, byte: u8) -> (result: bool)
    ensures
        result == spec_in_class(class, byte),
{
    match class {
        Class::Space => matches!(byte, b' ' | b'\t' | b'\r' | 0x0C),
        Class::Digit => matches!(byte, b'0'..=b'9'),
        Class::Hex => matches!(byte, b'0'..=b'9' | b'a'..=b'f' | b'A'..=b'F'),
        Class::Name => matches!(byte, b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'.' | b'_' | 0x80..=0xFF),
    }
}

pub fn next_is(bytes: &[u8], index: usize, byte: u8) -> (result: bool)
    ensures
        result == (index < bytes@.len() && bytes@[index as int] == byte),
{
    index < bytes.len() && bytes[index] == byte
}

pub fn skip(bytes: &[u8], from: usize, class: Class) -> (end: usize)
    requires
        from <= bytes@.len(),
    ensures
        from <= end <= bytes@.len(),
        from < bytes@.len() && spec_in_class(class, bytes@[from as int]) ==> from < end,
{
    let mut end = from;
    while end < bytes.len() && in_class(class, bytes[end])
        invariant
            from <= end <= bytes@.len(),
            from < bytes@.len() && spec_in_class(class, bytes@[from as int]) && end == from
                ==> end < bytes@.len() && spec_in_class(class, bytes@[end as int]),
        decreases bytes@.len() - end,
    {
        end += 1;
    }
    end
}

pub fn skip_until(bytes: &[u8], from: usize, stop: u8) -> (end: usize)
    requires
        starts_inside(bytes@, from as int),
        bytes@[from as int] != stop,
    ensures
        from < end <= bytes@.len(),
{
    let mut end = from + 1;
    while end < bytes.len() && bytes[end] != stop
        invariant
            from < end <= bytes@.len(),
        decreases bytes@.len() - end,
    {
        end += 1;
    }
    end
}

pub fn scan_number(bytes: &[u8], at: usize) -> (end: usize)
    requires
        starts_inside(bytes@, at as int),
        spec_in_class(Class::Digit, bytes@[at as int]) || (bytes@[at as int] == 46u8 && at + 1
            < bytes@.len() && spec_in_class(Class::Digit, bytes@[at + 1])),
    ensures
        at < end <= bytes@.len(),
{
    let hex = bytes[at] == b'0' && (next_is(bytes, at + 1, b'x') || next_is(bytes, at + 1, b'X'));
    let digits = if hex {
        Class::Hex
    } else {
        Class::Digit
    };
    let mut end = skip(bytes, if hex { at + 2 } else { at }, digits);
    if next_is(bytes, end, b'.') {
        end = skip(bytes, end + 1, digits);
    }
    let (lower, upper) = if hex {
        (b'p', b'P')
    } else {
        (b'e', b'E')
    };
    if next_is(bytes, end, lower) || next_is(bytes, end, upper) {
        let sign = next_is(bytes, end + 1, b'+') || next_is(bytes, end + 1, b'-');
        let first = if sign {
            end + 2
        } else {
            end + 1
        };
        if first < bytes.len() && in_class(Class::Digit, bytes[first]) {
            end = skip(bytes, first, Class::Digit);
        }
    }
    if next_is(bytes, end, b'L') || next_is(bytes, end, b'i') {
        end += 1;
    }
    end
}

pub fn scan_quoted(bytes: &[u8], at: usize) -> (result: (usize, bool))
    requires
        starts_inside(bytes@, at as int),
    ensures
        at < result.0 <= bytes@.len(),
{
    let quote = bytes[at];
    let mut index = at + 1;
    while index < bytes.len()
        invariant
            at < index <= bytes@.len(),
        decreases bytes@.len() - index,
    {
        let byte = bytes[index];
        if byte == quote {
            return (index + 1, true);
        }
        if byte == b'\\' && index + 1 < bytes.len() {
            index += 2;
        } else {
            index += 1;
        }
    }
    (bytes.len(), false)
}

pub fn scan_special(bytes: &[u8], at: usize) -> (result: (usize, bool))
    requires
        starts_inside(bytes@, at as int),
    ensures
        at < result.0 <= bytes@.len(),
{
    let mut index = at + 1;
    while index < bytes.len() && bytes[index] != b'%' && bytes[index] != b'\n'
        invariant
            at < index <= bytes@.len(),
        decreases bytes@.len() - index,
    {
        index += 1;
    }
    if next_is(bytes, index, b'%') {
        (index + 1, true)
    } else {
        (index, false)
    }
}

}
