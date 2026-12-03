#[cfg(test)]
mod tests;

enum Casing {
    Keep,
    Capitals,
    Initials,
}

fn is_word(letter: char) -> bool {
    letter.is_ascii_alphanumeric() || !letter.is_ascii()
}

fn casing_of(matched: &str) -> Casing {
    let mut previous = '\n';
    let mut lower = false;
    let mut upper = false;
    let mut long_word = false;
    let mut plain_initial = false;
    for letter in matched.chars() {
        let initial = !is_word(previous);
        if letter.is_lowercase() {
            lower = true;
            plain_initial |= initial;
            long_word |= !initial;
        } else if letter.is_uppercase() {
            upper = true;
            long_word |= !initial;
        } else {
            plain_initial |= initial;
        }
        previous = letter;
    }
    if !lower && long_word {
        Casing::Capitals
    } else if !plain_initial && long_word {
        Casing::Initials
    } else if !plain_initial && upper {
        Casing::Capitals
    } else {
        Casing::Keep
    }
}

fn with_initials(text: &str) -> String {
    let mut previous = '\n';
    let mut out = String::with_capacity(text.len());
    for letter in text.chars() {
        if is_word(previous) {
            out.push(letter);
        } else {
            out.extend(letter.to_uppercase());
        }
        previous = letter;
    }
    out
}

pub(super) fn transferred(matched: &str, replacement: &str) -> String {
    match casing_of(matched) {
        Casing::Keep => replacement.to_owned(),
        Casing::Capitals => replacement.to_uppercase(),
        Casing::Initials => with_initials(replacement),
    }
}
