use vstd::prelude::*;

#[cfg(test)]
mod tests;

verus! {

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    R,
    Toml,
    Markdown,
    Text,
    Directory,
}

#[allow(clippy::manual_is_ascii_check, reason = "Verus has no specification for is_ascii_uppercase")]
fn lower(byte: u8) -> u8 {
    if matches!(byte, b'A'..=b'Z') {
        byte + 32
    } else {
        byte
    }
}

fn extension_start(bytes: &[u8]) -> (result: usize)
    ensures
        result <= bytes@.len(),
{
    let mut index = bytes.len();
    while index > 0 && bytes[index - 1] != b'.'
        invariant
            index <= bytes@.len(),
        decreases index,
    {
        index -= 1;
    }
    if index == 0 {
        bytes.len()
    } else {
        index
    }
}

fn is_word(bytes: &[u8], from: usize, word: &str) -> bool
    requires
        from <= bytes@.len(),
{
    let word = word.as_bytes();
    if bytes.len() - from != word.len() {
        return false;
    }
    let mut index = 0;
    while index < word.len()
        invariant
            from <= bytes@.len(),
            bytes@.len() - from == word@.len(),
            index <= word@.len(),
        decreases word@.len() - index,
    {
        if lower(bytes[from + index]) != word[index] {
            return false;
        }
        index += 1;
    }
    true
}

#[must_use]
pub fn mode_of(name: &str) -> Mode {
    let bytes = name.as_bytes();
    let from = extension_start(bytes);
    let whole = is_word(bytes, 0, "namespace") || is_word(bytes, 0, "citation");
    if whole || is_word(bytes, from, "r") || is_word(bytes, from, "rprofile") {
        Mode::R
    } else if is_word(bytes, from, "toml") {
        Mode::Toml
    } else if is_word(bytes, from, "md") || is_word(bytes, from, "rmd") || is_word(bytes, from, "qmd")
        || is_word(bytes, from, "markdown") {
        Mode::Markdown
    } else {
        Mode::Text
    }
}

}
