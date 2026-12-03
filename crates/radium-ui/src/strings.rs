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
}

impl Text {
    pub const ALL: [Text; 20] = [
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
        Text::ModeLine => "{buffer}   ({line},{column})   {mode}",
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
