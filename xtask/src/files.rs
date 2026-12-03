#[cfg(test)]
mod tests;

use std::path::Path;

use crate::comments::{Language, comment_lines, language_of};
use crate::sizes::{LIMIT, excess_lines};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Finding {
    Comment(usize),
    TooLong(usize),
}

impl Finding {
    #[must_use]
    pub fn describe(self, path: &Path) -> String {
        let path = path.display();
        match self {
            Self::Comment(line) => format!("{path}:{line}: a comment"),
            Self::TooLong(count) => format!("{path}: {count} lines; the limit is {LIMIT}"),
        }
    }
}

#[must_use]
pub fn is_checked(path: &Path) -> bool {
    language_of(path).is_some()
}

#[must_use]
pub fn findings(path: &Path, source: &str) -> Vec<Finding> {
    let Some(language) = language_of(path) else {
        return Vec::new();
    };
    let mut found: Vec<Finding> = comment_lines(language, source)
        .into_iter()
        .map(Finding::Comment)
        .collect();
    if language == Language::Rust {
        found.extend(excess_lines(source).map(Finding::TooLong));
    }
    found
}
