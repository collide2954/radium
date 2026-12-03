pub mod claude;
pub mod gates;
pub mod proofs;
pub mod release;

use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, ExitCode};

use xtask::{commit_msg, dependencies, files, json, toml};

const HOOKS_PATH: &str = ".githooks";
const ALLOWLIST: &str = "design/dependencies.toml";

const USAGE: &str = "usage: cargo xtask <command>
commands:
  hooks               install the git hooks
  tools               install the pinned gate tools in .tools
  commit-msg <file>   check a commit message file
  files [paths]       find comments and files that are too long
  deps                check the dependency allowlist
  pre-commit          run the pre-commit gate
  pre-push            run the pre-push gate
  ci                  run the pre-commit gate and the pre-push gate
  verus               run the Verus proofs
  coverage            measure the coverage of each crate
  bump <part>         set the next patch version and move the changes in the changelog
  claude-file         check a written file (Claude Code hook)
  claude-command      check a shell command (Claude Code hook)
  claude-agents       block the agent tools (Claude Code hook)";

pub fn report(text: &str) {
    writeln!(std::io::stderr(), "{text}").ok();
}

pub fn failure(text: &str) -> ExitCode {
    report(text);
    ExitCode::FAILURE
}

pub fn usage() -> ExitCode {
    report(USAGE);
    ExitCode::from(2)
}

pub fn run(program: &str, arguments: &[&str]) -> ExitCode {
    match Command::new(program).args(arguments).status() {
        Ok(status) if status.success() => ExitCode::SUCCESS,
        Ok(_) => ExitCode::FAILURE,
        Err(error) => failure(&format!("cannot start {program}: {error}")),
    }
}

pub fn capture(program: &str, arguments: &[&str]) -> Result<String, String> {
    let output = Command::new(program)
        .args(arguments)
        .output()
        .map_err(|error| format!("cannot start {program}: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "{program} {} failed: {}",
            arguments.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    String::from_utf8(output.stdout).map_err(|_| format!("{program} gave text that is not UTF-8"))
}

pub fn metadata() -> Result<json::Value, String> {
    let text = capture(
        "cargo",
        &["metadata", "--format-version", "1", "--no-deps", "--quiet"],
    )?;
    json::parse(&text).map_err(|error| format!("cargo metadata: {}", error.describe()))
}

pub fn install_hooks() -> ExitCode {
    let installed = run("git", &["config", "core.hooksPath", HOOKS_PATH]);
    if installed == ExitCode::SUCCESS {
        report(&format!("the git hooks in {HOOKS_PATH} are installed"));
    }
    installed
}

pub fn check_commit_message(path: &str) -> ExitCode {
    let message = match fs::read_to_string(path) {
        Ok(message) => message,
        Err(error) => return failure(&format!("cannot read {path}: {error}")),
    };
    let problems = commit_msg::problems(&message);
    if problems.is_empty() {
        return ExitCode::SUCCESS;
    }
    report("the commit message does not obey the rules in CLAUDE.md:");
    for problem in problems {
        report(&format!("  - {}", problem.describe()));
    }
    ExitCode::FAILURE
}

pub fn check_files(paths: &[&str]) -> ExitCode {
    let listed = if paths.is_empty() {
        match project_files() {
            Ok(listed) => listed,
            Err(error) => return failure(&error),
        }
    } else {
        paths.iter().map(|path| (*path).to_owned()).collect()
    };
    let mut count = 0;
    for path in listed
        .iter()
        .map(Path::new)
        .filter(|path| files::is_checked(path))
    {
        let Ok(source) = fs::read_to_string(path) else {
            continue;
        };
        for finding in files::findings(path, &source) {
            report(&finding.describe(path));
            count += 1;
        }
    }
    if count == 0 {
        return ExitCode::SUCCESS;
    }
    failure(&format!(
        "{count} problems: remove the comments and divide the long files"
    ))
}

fn project_files() -> Result<Vec<String>, String> {
    let listed = capture(
        "git",
        &["ls-files", "--cached", "--others", "--exclude-standard"],
    )?;
    Ok(listed.lines().map(str::to_owned).collect())
}

pub fn check_dependencies() -> ExitCode {
    let metadata = match metadata() {
        Ok(metadata) => metadata,
        Err(error) => return failure(&error),
    };
    let allowlist = match fs::read_to_string(ALLOWLIST) {
        Ok(text) => text,
        Err(error) => return failure(&format!("cannot read {ALLOWLIST}: {error}")),
    };
    let allowlist = match toml::parse(&allowlist) {
        Ok(tables) => tables,
        Err(error) => return failure(&format!("{ALLOWLIST}: {}", error.describe())),
    };
    let problems = dependencies::problems(&metadata, &allowlist);
    if problems.is_empty() {
        return ExitCode::SUCCESS;
    }
    for problem in &problems {
        report(&problem.describe());
    }
    failure("ask the owner before you add a dependency, then record it with a reason and an ADR")
}
