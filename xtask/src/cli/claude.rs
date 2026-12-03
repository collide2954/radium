use std::fs;
use std::io::Read;
use std::path::Path;
use std::process::ExitCode;

use xtask::{claude, files, json};

use super::report;

const BLOCK: u8 = 2;

fn input() -> Option<json::Value> {
    let mut text = String::new();
    std::io::stdin().read_to_string(&mut text).ok()?;
    json::parse(&text).ok()
}

fn block(lines: &[String]) -> ExitCode {
    for line in lines {
        report(line);
    }
    ExitCode::from(BLOCK)
}

pub fn file() -> ExitCode {
    let Some(input) = input() else {
        return ExitCode::SUCCESS;
    };
    let Some(path) = claude::file_of(&input).map(Path::new) else {
        return ExitCode::SUCCESS;
    };
    let inside = std::env::current_dir().is_ok_and(|root| path.starts_with(root));
    if !inside || !files::is_checked(path) {
        return ExitCode::SUCCESS;
    }
    let Ok(source) = fs::read_to_string(path) else {
        return ExitCode::SUCCESS;
    };
    let found: Vec<String> = files::findings(path, &source)
        .into_iter()
        .map(|finding| finding.describe(path))
        .collect();
    if found.is_empty() {
        return ExitCode::SUCCESS;
    }
    block(&found)
}

pub fn command() -> ExitCode {
    let Some(input) = input() else {
        return ExitCode::SUCCESS;
    };
    let Some(command) = claude::command_of(&input) else {
        return ExitCode::SUCCESS;
    };
    let found: Vec<String> = claude::blocks(command)
        .into_iter()
        .map(|found| found.describe().to_owned())
        .collect();
    if found.is_empty() {
        return ExitCode::SUCCESS;
    }
    block(&found)
}

pub fn agents() -> ExitCode {
    block(&["do not use agents: do all work in the main session (CLAUDE.md)".to_owned()])
}
