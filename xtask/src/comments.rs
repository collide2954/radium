use std::path::Path;

#[cfg(test)]
mod tests;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    Rust,
    Toml,
}

#[must_use]
pub fn language_of(path: &Path) -> Option<Language> {
    match path.extension()?.to_str()? {
        "rs" => Some(Language::Rust),
        "toml" => Some(Language::Toml),
        _ => None,
    }
}

#[must_use]
pub fn comment_lines(language: Language, source: &str) -> Vec<usize> {
    match language {
        Language::Rust => rust_comment_lines(source),
        Language::Toml => toml_comment_lines(source),
    }
}

#[must_use]
pub fn rust_comment_lines(source: &str) -> Vec<usize> {
    let mut scanner = Scanner::new(source);
    while let Some(c) = scanner.peek(0) {
        scanner.rust_step(c);
    }
    scanner.found
}

#[must_use]
pub fn toml_comment_lines(source: &str) -> Vec<usize> {
    let mut scanner = Scanner::new(source);
    while let Some(c) = scanner.peek(0) {
        scanner.toml_step(c);
    }
    scanner.found
}

struct Scanner {
    chars: Vec<char>,
    at: usize,
    line: usize,
    found: Vec<usize>,
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

impl Scanner {
    fn new(source: &str) -> Self {
        Self {
            chars: source.chars().collect(),
            at: 0,
            line: 1,
            found: Vec::new(),
        }
    }

    fn peek(&self, offset: usize) -> Option<char> {
        self.chars.get(self.at + offset).copied()
    }

    fn bump(&mut self) {
        if self.peek(0) == Some('\n') {
            self.line += 1;
        }
        self.at += 1;
    }

    fn bump_many(&mut self, count: usize) {
        for _ in 0..count {
            self.bump();
        }
    }

    fn starts_with(&self, text: &str) -> bool {
        text.chars()
            .enumerate()
            .all(|(index, c)| self.peek(index) == Some(c))
    }

    fn record(&mut self) {
        if self.found.last() != Some(&self.line) {
            self.found.push(self.line);
        }
    }

    fn skip_line(&mut self) {
        while self.peek(0).is_some_and(|c| c != '\n') {
            self.bump();
        }
    }

    fn rust_step(&mut self, c: char) {
        match c {
            '/' if self.peek(1) == Some('/') => {
                self.record();
                self.skip_line();
            }
            '/' if self.peek(1) == Some('*') => {
                self.record();
                self.skip_block();
            }
            '"' => {
                self.bump();
                self.skip_escaped_until('"');
            }
            '\'' => self.skip_char_or_lifetime(),
            '#' => {
                if self.is_doc_attribute() {
                    self.record();
                }
                self.bump();
            }
            c if is_word_char(c) => self.skip_word(),
            _ => self.bump(),
        }
    }

    fn skip_block(&mut self) {
        self.bump_many(2);
        let mut depth = 1_usize;
        while depth > 0 && self.peek(0).is_some() {
            if self.starts_with("/*") {
                depth += 1;
                self.bump_many(2);
            } else if self.starts_with("*/") {
                depth -= 1;
                self.bump_many(2);
            } else {
                self.bump();
            }
        }
    }

    fn skip_escaped_until(&mut self, close: char) {
        while let Some(c) = self.peek(0) {
            self.bump();
            if c == '\\' {
                self.bump();
            } else if c == close {
                return;
            }
        }
    }

    fn skip_char_or_lifetime(&mut self) {
        if self.peek(1) == Some('\\') {
            self.bump_many(3);
            while self.peek(0).is_some_and(|c| c != '\'') {
                self.bump();
            }
            self.bump();
        } else if self.peek(2) == Some('\'') {
            self.bump_many(3);
        } else {
            self.bump();
        }
    }

    fn is_doc_attribute(&self) -> bool {
        let mut offset = 1;
        if self.peek(offset) == Some('!') {
            offset += 1;
        }
        offset = self.skip_spaces_from(offset);
        if self.peek(offset) != Some('[') {
            return false;
        }
        offset = self.skip_spaces_from(offset + 1);
        let word: String = (offset..offset + 3).filter_map(|i| self.peek(i)).collect();
        word == "doc" && !self.peek(offset + 3).is_some_and(is_word_char)
    }

    fn skip_spaces_from(&self, mut offset: usize) -> usize {
        while self.peek(offset).is_some_and(char::is_whitespace) {
            offset += 1;
        }
        offset
    }

    fn skip_word(&mut self) {
        let start = self.at;
        while self.peek(0).is_some_and(is_word_char) {
            self.bump();
        }
        let word: String = self.chars[start..self.at].iter().collect();
        match (word.as_str(), self.peek(0)) {
            ("r" | "br" | "cr", Some('#' | '"')) => self.skip_raw(),
            ("b" | "c", Some('"')) => {
                self.bump();
                self.skip_escaped_until('"');
            }
            _ => {}
        }
    }

    fn skip_raw(&mut self) {
        let mut hashes = 0;
        while self.peek(0) == Some('#') {
            hashes += 1;
            self.bump();
        }
        if self.peek(0) != Some('"') {
            return;
        }
        self.bump();
        let close: String = std::iter::once('"')
            .chain(std::iter::repeat_n('#', hashes))
            .collect();
        while self.peek(0).is_some() {
            if self.starts_with(&close) {
                self.bump_many(close.len());
                return;
            }
            self.bump();
        }
    }

    fn toml_step(&mut self, c: char) {
        match c {
            '#' => {
                self.record();
                self.skip_line();
            }
            '"' if self.starts_with("\"\"\"") => {
                self.bump_many(3);
                self.skip_toml_until("\"\"\"", true);
            }
            '\'' if self.starts_with("'''") => {
                self.bump_many(3);
                self.skip_toml_until("'''", false);
            }
            '"' => {
                self.bump();
                self.skip_escaped_until('"');
            }
            '\'' => {
                self.bump();
                while self.peek(0).is_some_and(|c| c != '\'') {
                    self.bump();
                }
                self.bump();
            }
            _ => self.bump(),
        }
    }

    fn skip_toml_until(&mut self, close: &str, escapes: bool) {
        while let Some(c) = self.peek(0) {
            if self.starts_with(close) {
                self.bump_many(close.len());
                return;
            }
            self.bump();
            if escapes && c == '\\' {
                self.bump();
            }
        }
    }
}
