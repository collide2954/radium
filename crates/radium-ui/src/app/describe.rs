use radium_command::dispatcher::inserted_char;
use radium_keymap::key::Key;
use radium_keymap::keymap::Lookup;
use radium_keymap::notation::describe;

use super::App;
use crate::strings::{Text, english, fill};

#[cfg(test)]
mod tests;

pub const DESCRIBE_KEY_BRIEFLY: &str = "describe-key-briefly";
const SELF_INSERT: &str = "self-insert-command";

impl App {
    pub(super) fn open_describe(&mut self) {
        self.describing = Some(Vec::new());
        english(Text::DescribeKey).clone_into(&mut self.echo);
    }

    pub(super) fn press_in_describe(&mut self, key: Key) -> bool {
        let Some(mut keys) = self.describing.take() else {
            return false;
        };
        keys.push(key);
        let shown = describe(&keys);
        let command = match self.keymap.lookup(&keys) {
            Lookup::Prefix => {
                let pending = fill(english(Text::Pending), &[("keys", &shown)]);
                self.echo = format!("{}{pending}", english(Text::DescribeKey));
                self.describing = Some(keys);
                return true;
            }
            Lookup::Command(name) => Some(name),
            Lookup::Unbound if keys.len() == 1 && inserted_char(key).is_some() => {
                Some(SELF_INSERT.to_owned())
            }
            Lookup::Unbound => None,
        };
        self.echo = match command {
            Some(name) => fill(
                english(Text::RunsCommand),
                &[("keys", &shown), ("command", &name)],
            ),
            None => fill(english(Text::Undefined), &[("keys", &shown)]),
        };
        true
    }
}
