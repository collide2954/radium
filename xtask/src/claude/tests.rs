use super::{Block, blocks, command_of, file_of};
use crate::json;

#[test]
fn reads_the_file_and_the_command_of_a_hook_input() {
    let input = json::parse(
        "{\"tool_name\": \"Write\", \"tool_input\": {\"file_path\": \"/w/a.rs\", \"command\": \"ls\"}}",
    )
    .unwrap();
    assert_eq!(file_of(&input), Some("/w/a.rs"));
    assert_eq!(command_of(&input), Some("ls"));
    assert_eq!(file_of(&json::parse("{}").unwrap()), None);
}

#[test]
fn allows_normal_commands() {
    for command in [
        "git commit -q -m \"feat(text): add the rope\"",
        "git status && cargo test",
        "git config core.hooksPath .githooks",
        "git config --get core.hooksPath",
        "grep -n pattern file",
        "git push -n origin master",
    ] {
        assert_eq!(blocks(command), Vec::new(), "{command}");
    }
}

#[test]
fn blocks_skipped_hooks() {
    for command in [
        "git commit --no-verify -m x",
        "git push --no-verify",
        "git commit -n -m x",
        "cargo fmt && git commit -qn -m x",
        "git -C . commit -an -m x",
    ] {
        assert_eq!(blocks(command), vec![Block::NoVerify], "{command}");
    }
}

#[test]
fn blocks_changes_to_the_hooks_path() {
    for command in [
        "git config core.hooksPath /tmp/none",
        "git config --unset core.hooksPath",
        "git -c core.hooksPath=/dev/null commit -m x",
        "git config core.hookspath ''",
    ] {
        assert_eq!(blocks(command), vec![Block::HooksPath], "{command}");
    }
}

#[test]
fn blocks_co_authors() {
    assert_eq!(
        blocks("git commit -m x -m \"Co-authored-by: a <b>\""),
        vec![Block::CoAuthor]
    );
}

#[test]
fn describes_each_block() {
    for block in [Block::NoVerify, Block::HooksPath, Block::CoAuthor] {
        assert_ne!(block.describe(), "");
    }
}
