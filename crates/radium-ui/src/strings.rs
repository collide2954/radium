#[cfg(test)]
mod tests;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Text {
    AppName,
    Title,
    ScratchName,
    ScratchText,
    ModeLine,
    RMode,
    Undefined,
    NotReady,
    BeginningOfBuffer,
    EndOfBuffer,
    NoMark,
    EmptyKillRing,
    NoUndo,
    NoRedo,
    Quit,
    Refused,
    NotYank,
    Pending,
    ExtendedCommand,
    Count,
    Modified,
    Unmodified,
    FindFile,
    SwitchBuffer,
    NewFile,
    Wrote,
    NoChanges,
    NoFile,
    Denied,
    NotText,
    CannotOpen,
    CannotWrite,
    NoFolder,
    Twin,
    TomlMode,
    MarkdownMode,
    TextMode,
    KillBuffer,
    KillChanged,
    Yes,
    No,
    WriteFile,
    Isearch,
    Failing,
    Wrapped,
    FailingWrapped,
    Backward,
    MarkSaved,
    GotoLine,
    MarkSet,
    ProjectFile,
    ReadOnly,
    DiredMode,
    QueryReplace,
    ReplaceWith,
    Replacing,
    ReplacedOne,
    ReplacedMany,
    EndsPrematurely,
    Unbalanced,
    ZapToChar,
    SearchFailed,
    DescribeKey,
    RunsCommand,
}

impl Text {
    pub const ALL: [Text; 64] = [
        Text::AppName,
        Text::Title,
        Text::ScratchName,
        Text::ScratchText,
        Text::ModeLine,
        Text::RMode,
        Text::Undefined,
        Text::NotReady,
        Text::BeginningOfBuffer,
        Text::EndOfBuffer,
        Text::NoMark,
        Text::EmptyKillRing,
        Text::NoUndo,
        Text::NoRedo,
        Text::Quit,
        Text::Refused,
        Text::NotYank,
        Text::Pending,
        Text::ExtendedCommand,
        Text::Count,
        Text::Modified,
        Text::Unmodified,
        Text::FindFile,
        Text::SwitchBuffer,
        Text::NewFile,
        Text::Wrote,
        Text::NoChanges,
        Text::NoFile,
        Text::Denied,
        Text::NotText,
        Text::CannotOpen,
        Text::CannotWrite,
        Text::NoFolder,
        Text::Twin,
        Text::TomlMode,
        Text::MarkdownMode,
        Text::TextMode,
        Text::KillBuffer,
        Text::KillChanged,
        Text::Yes,
        Text::No,
        Text::WriteFile,
        Text::Isearch,
        Text::Failing,
        Text::Wrapped,
        Text::FailingWrapped,
        Text::Backward,
        Text::MarkSaved,
        Text::GotoLine,
        Text::MarkSet,
        Text::ProjectFile,
        Text::ReadOnly,
        Text::DiredMode,
        Text::QueryReplace,
        Text::ReplaceWith,
        Text::Replacing,
        Text::ReplacedOne,
        Text::ReplacedMany,
        Text::EndsPrematurely,
        Text::Unbalanced,
        Text::ZapToChar,
        Text::SearchFailed,
        Text::DescribeKey,
        Text::RunsCommand,
    ];
}

#[must_use]
pub fn english(text: Text) -> &'static str {
    match text {
        Text::AppName => "radium",
        Text::Title => "{buffer} - {app}",
        Text::ScratchName => "*scratch*",
        Text::ScratchText => {
            "# This buffer is for R code that is not saved.\n# Type C-x C-f to open a file.\n\n"
        }
        Text::ModeLine => "{state}  {buffer}   ({line},{column})   {mode}",
        Text::RMode => "R",
        Text::Undefined => "{keys} is undefined",
        Text::NotReady => "{command} is not available yet",
        Text::BeginningOfBuffer => "Beginning of buffer",
        Text::EndOfBuffer => "End of buffer",
        Text::NoMark => "The mark is not set now, so there is no region",
        Text::EmptyKillRing => "Kill ring is empty",
        Text::NoUndo => "No further undo information",
        Text::NoRedo => "No further redo information",
        Text::Quit => "Quit",
        Text::Refused => "Cannot do this here",
        Text::NotYank => "Previous command was not a yank",
        Text::Pending => "{keys}-",
        Text::ExtendedCommand => "M-x ",
        Text::Count => "{index}/{total} ",
        Text::Modified => "**",
        Text::Unmodified => "--",
        Text::FindFile => "Find file: {directory}",
        Text::SwitchBuffer => "Switch to buffer: ",
        Text::NewFile => "(New file)",
        Text::Wrote => "Wrote {path}",
        Text::NoChanges => "(No changes need to be saved)",
        Text::NoFile => "Buffer {buffer} has no file",
        Text::Denied => "Permission denied: {path}",
        Text::NotText => "{path} is not UTF-8 text",
        Text::CannotOpen => "Cannot open {path}: {reason}",
        Text::CannotWrite => "Cannot write {path}: {reason}",
        Text::NoFolder => "The folder of {path} does not exist",
        Text::Twin => "{name}<{count}>",
        Text::TomlMode => "TOML",
        Text::MarkdownMode => "Markdown",
        Text::TextMode => "Text",
        Text::KillBuffer => "Kill buffer: ",
        Text::KillChanged => "Buffer {buffer} modified; kill anyway? ",
        Text::Yes => "yes",
        Text::No => "no",
        Text::WriteFile => "Write file: {directory}",
        _ => command_english(text),
    }
}

fn command_english(text: Text) -> &'static str {
    match text {
        Text::Isearch => "{state}I-search{direction}: {string}",
        Text::Failing => "Failing ",
        Text::Wrapped => "Wrapped ",
        Text::FailingWrapped => "Failing wrapped ",
        Text::Backward => " backward",
        Text::MarkSaved => "Mark saved where search started",
        Text::GotoLine => "Goto line: ",
        Text::MarkSet => "Mark set",
        Text::ProjectFile => "Find file in {root}: ",
        Text::ReadOnly => "Buffer is read-only",
        Text::DiredMode => "Dired",
        Text::QueryReplace => "Query replace: ",
        Text::ReplaceWith => "Query replace {from} with: ",
        Text::Replacing => "Query replacing {from} with {to}: (? for help) ",
        Text::ReplacedOne => "Replaced {count} occurrence",
        Text::ReplacedMany => "Replaced {count} occurrences",
        Text::EndsPrematurely => "Containing expression ends prematurely",
        Text::Unbalanced => "Unbalanced parentheses",
        Text::ZapToChar => "Zap to char: ",
        Text::SearchFailed => "Search failed: \"{string}\"",
        Text::DescribeKey => "Describe the following key: ",
        Text::RunsCommand => "{keys} runs the command {command}",
        _ => "",
    }
}

#[must_use]
pub fn fill(template: &str, values: &[(&str, &str)]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let found = after.find('}').and_then(|close| {
            let name = &after[..close];
            values
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| (*value, close))
        });
        if let Some((value, close)) = found {
            out.push_str(value);
            rest = &after[close + 1..];
        } else {
            out.push('{');
            rest = after;
        }
    }
    out.push_str(rest);
    out
}
