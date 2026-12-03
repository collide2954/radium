mod cli;

use std::process::ExitCode;

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = arguments.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["hooks"] => cli::install_hooks(),
        ["tools"] => cli::gates::install_tools(),
        ["commit-msg", path] => cli::check_commit_message(path),
        ["files", paths @ ..] => cli::check_files(paths),
        ["deps"] => cli::check_dependencies(),
        ["pre-commit"] => cli::gates::pre_commit(),
        ["pre-push"] => cli::gates::pre_push(),
        ["ci"] => cli::gates::ci(),
        ["verus"] => cli::proofs::verus(),
        ["coverage"] => cli::gates::coverage(),
        ["bump", part] => cli::release::bump(part),
        ["claude-file"] => cli::claude::file(),
        ["claude-command"] => cli::claude::command(),
        ["claude-agents"] => cli::claude::agents(),
        _ => cli::usage(),
    }
}
