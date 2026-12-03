#[cfg(test)]
mod tests;

use crate::json;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Block {
    NoVerify,
    HooksPath,
    CoAuthor,
}

impl Block {
    #[must_use]
    pub fn describe(self) -> &'static str {
        match self {
            Self::NoVerify => {
                "do not skip the git hooks: --no-verify and git commit -n are forbidden"
            }
            Self::HooksPath => "do not change core.hooksPath: the hooks stay in .githooks",
            Self::CoAuthor => "do not add Co-Authored-By lines: a commit message is one line",
        }
    }
}

#[must_use]
pub fn file_of(input: &json::Value) -> Option<&str> {
    input.get("tool_input")?.get("file_path")?.as_str()
}

#[must_use]
pub fn command_of(input: &json::Value) -> Option<&str> {
    input.get("tool_input")?.get("command")?.as_str()
}

#[must_use]
pub fn blocks(command: &str) -> Vec<Block> {
    let segments: Vec<Vec<&str>> = command
        .split([';', '|', '&', '\n'])
        .map(|segment| {
            segment
                .split_whitespace()
                .map(|word| word.trim_matches(['"', '\'']))
                .collect()
        })
        .collect();
    let mut found = Vec::new();
    if command.contains("--no-verify") || segments.iter().any(|words| skips_hooks(words)) {
        found.push(Block::NoVerify);
    }
    if segments.iter().any(|words| changes_hooks_path(words)) {
        found.push(Block::HooksPath);
    }
    if command.to_ascii_lowercase().contains("co-authored-by") {
        found.push(Block::CoAuthor);
    }
    found
}

fn skips_hooks(words: &[&str]) -> bool {
    let Some(git) = words.iter().position(|word| *word == "git") else {
        return false;
    };
    let Some(commit) = words[git..].iter().position(|word| *word == "commit") else {
        return false;
    };
    words[git + commit + 1..].iter().any(|word| {
        word.strip_prefix('-').is_some_and(|flags| {
            !flags.is_empty()
                && flags.chars().all(|c| c.is_ascii_alphabetic())
                && flags.contains('n')
        })
    })
}

fn changes_hooks_path(words: &[&str]) -> bool {
    let Some(index) = words
        .iter()
        .position(|word| word.to_ascii_lowercase().contains("core.hookspath"))
    else {
        return false;
    };
    if words[index].contains('=') {
        return true;
    }
    let unsets = words[..index]
        .iter()
        .any(|word| word.starts_with("--unset") || *word == "--remove-section");
    unsets
        || words
            .get(index + 1)
            .is_some_and(|next| *next != ".githooks")
}
