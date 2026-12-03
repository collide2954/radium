#[cfg(test)]
mod tests;

pub const TYPES: [&str; 9] = [
    "feat", "fix", "test", "refactor", "perf", "docs", "chore", "build", "ci",
];

pub const LIMIT: usize = 72;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    Empty,
    MoreThanOneLine,
    TooLong(usize),
    NoType,
    UnknownType(String),
    BadScope,
    NoSubject,
    UpperCase,
    EndsWithPeriod,
    CoAuthor,
}

impl Problem {
    #[must_use]
    pub fn describe(&self) -> String {
        match self {
            Self::Empty => "the message is empty".to_owned(),
            Self::MoreThanOneLine => "write one line only: no body and no trailers".to_owned(),
            Self::TooLong(length) => {
                format!("the line has {length} characters; the limit is {LIMIT}")
            }
            Self::NoType => "start with a type, for example `feat: `".to_owned(),
            Self::UnknownType(kind) => {
                format!("`{kind}` is not a type; use one of {}", TYPES.join(", "))
            }
            Self::BadScope => "a scope has lower case letters, digits and hyphens only".to_owned(),
            Self::NoSubject => "write one space and a subject after the colon".to_owned(),
            Self::UpperCase => "use lower case".to_owned(),
            Self::EndsWithPeriod => "do not end the line with a period".to_owned(),
            Self::CoAuthor => "do not add Co-Authored-By lines".to_owned(),
        }
    }
}

#[must_use]
pub fn problems(message: &str) -> Vec<Problem> {
    let lines = meaningful_lines(message);
    let Some(first) = lines.first() else {
        return vec![Problem::Empty];
    };
    let mut found = Vec::new();
    if lines.len() > 1 {
        found.push(Problem::MoreThanOneLine);
    }
    if message.to_ascii_lowercase().contains("co-authored-by") {
        found.push(Problem::CoAuthor);
    }
    found.extend(line_problems(first));
    found
}

fn meaningful_lines(message: &str) -> Vec<&str> {
    let mut lines: Vec<&str> = message
        .lines()
        .filter(|line| !line.starts_with('#'))
        .collect();
    while lines.last().is_some_and(|line| line.trim().is_empty()) {
        lines.pop();
    }
    lines
}

fn line_problems(line: &str) -> Vec<Problem> {
    let length = line.chars().count();
    if length > LIMIT {
        return vec![Problem::TooLong(length)];
    }
    let Some((header, subject)) = line.split_once(':') else {
        return vec![Problem::NoType];
    };
    if let Some(problem) = header_problem(header) {
        return vec![problem];
    }
    if let Some(problem) = subject_problem(subject) {
        return vec![problem];
    }
    if line.chars().any(|c| c.is_ascii_uppercase()) {
        return vec![Problem::UpperCase];
    }
    Vec::new()
}

fn header_problem(header: &str) -> Option<Problem> {
    let header = header.strip_suffix('!').unwrap_or(header);
    let (kind, scope) = match header.split_once('(') {
        Some((kind, rest)) => (kind, Some(rest)),
        None => (header, None),
    };
    if !TYPES.contains(&kind) {
        return Some(Problem::UnknownType(kind.to_owned()));
    }
    match scope {
        Some(rest) if !is_scope(rest) => Some(Problem::BadScope),
        _ => None,
    }
}

fn is_scope(rest: &str) -> bool {
    rest.strip_suffix(')').is_some_and(|scope| {
        !scope.is_empty()
            && scope
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    })
}

fn subject_problem(subject: &str) -> Option<Problem> {
    let Some(text) = subject.strip_prefix(' ') else {
        return Some(Problem::NoSubject);
    };
    if text.is_empty() || text.starts_with(char::is_whitespace) {
        return Some(Problem::NoSubject);
    }
    if text.ends_with('.') {
        return Some(Problem::EndsWithPeriod);
    }
    None
}
