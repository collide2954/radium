use vstd::prelude::*;

verus! {

pub open spec fn starts_inside(bytes: Seq<u8>, at: int) -> bool {
    0 <= at < bytes.len() <= usize::MAX
}

pub open spec fn spec_is_bare(byte: u8) -> bool {
    (97u8 <= byte <= 122u8) || (65u8 <= byte <= 90u8) || (48u8 <= byte <= 57u8) || byte == 95u8
        || byte == 45u8
}

#[allow(clippy::manual_is_ascii_check, reason = "a match keeps the Verus proof simple")]
pub fn is_bare(byte: u8) -> (result: bool)
    ensures
        result == spec_is_bare(byte),
{
    matches!(byte, b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'_' | b'-')
}

pub fn is_line_end(byte: u8) -> bool {
    byte == b'\n' || byte == b'\r'
}

pub fn next_is(bytes: &[u8], index: usize, byte: u8) -> (result: bool)
    ensures
        result == (index < bytes@.len() && bytes@[index as int] == byte),
{
    index < bytes.len() && bytes[index] == byte
}

pub fn skip_while(bytes: &[u8], from: usize, bare: bool) -> (end: usize)
    requires
        starts_inside(bytes@, from as int),
    ensures
        from < end <= bytes@.len(),
{
    let mut end = from + 1;
    while end < bytes.len() && (if bare {
        is_bare(bytes[end])
    } else {
        bytes[end] == b' ' || bytes[end] == b'\t'
    })
        invariant
            from < end <= bytes@.len(),
        decreases bytes@.len() - end,
    {
        end += 1;
    }
    end
}

pub fn skip_comment(bytes: &[u8], from: usize) -> (end: usize)
    requires
        starts_inside(bytes@, from as int),
    ensures
        from < end <= bytes@.len(),
{
    let mut end = from + 1;
    while end < bytes.len() && !is_line_end(bytes[end])
        invariant
            from < end <= bytes@.len(),
        decreases bytes@.len() - end,
    {
        end += 1;
    }
    end
}

pub fn scan_line_string(bytes: &[u8], at: usize, escapes: bool) -> (result: (usize, bool))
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
        if is_line_end(byte) {
            return (index, false);
        }
        if escapes && byte == b'\\' && index + 1 < bytes.len() && !is_line_end(bytes[index + 1]) {
            index += 2;
        } else {
            index += 1;
        }
    }
    (index, false)
}

pub fn scan_long_string(bytes: &[u8], at: usize, escapes: bool) -> (result: (usize, bool))
    requires
        starts_inside(bytes@, at as int),
        at + 3 <= bytes@.len(),
    ensures
        at < result.0 <= bytes@.len(),
{
    let quote = bytes[at];
    let mut index = at + 3;
    while index < bytes.len()
        invariant
            at < index <= bytes@.len(),
        decreases bytes@.len() - index,
    {
        let byte = bytes[index];
        if byte == quote && next_is(bytes, index + 1, quote) && next_is(bytes, index + 2, quote) {
            let mut end = index + 3;
            while end - index < 5 && next_is(bytes, end, quote)
                invariant
                    index + 3 <= end <= bytes@.len(),
                    end - index <= 5,
                    bytes@.len() <= usize::MAX,
                    at < index,
                decreases 5 - (end - index),
            {
                end += 1;
            }
            return (end, true);
        }
        if escapes && byte == b'\\' && index + 1 < bytes.len() {
            index += 2;
        } else {
            index += 1;
        }
    }
    (index, false)
}

}
