use iced::keyboard;
use iced::theme::Palette;
use iced::{Subscription, Theme};
use radium_buffer::buffer::Buffer;
use radium_buffer::kill_ring::KillRing;
use radium_command::command::Command;
use radium_command::dispatcher::{Dispatcher, Outcome};
use radium_keymap::key::Key;
use radium_keymap::keymap::Keymap;
use radium_minibuffer::minibuffer::Minibuffer;

use crate::keys::translate;
use crate::strings::{Text, english, fill};
use crate::tokens::{ACCENT, BACKGROUND, DANGER, TEXT, WARNING};

mod prompt;
mod view;

#[cfg(test)]
mod tests;

#[derive(Debug, Clone)]
pub enum Message {
    Key(keyboard::Event),
}

pub struct App {
    buffer: Buffer,
    ring: KillRing,
    keymap: Keymap,
    dispatcher: Dispatcher,
    echo: String,
    minibuffer: Option<Minibuffer>,
}

impl Default for App {
    fn default() -> Self {
        App::new()
    }
}

fn refusal(command: Command) -> Text {
    match command {
        Command::BackwardChar | Command::PreviousLine => Text::BeginningOfBuffer,
        Command::ForwardChar | Command::NextLine => Text::EndOfBuffer,
        Command::KillRegion | Command::ExchangePointAndMark => Text::NoMark,
        Command::Yank => Text::EmptyKillRing,
        Command::YankPop => Text::NotYank,
        Command::Undo => Text::NoUndo,
        Command::UndoRedo => Text::NoRedo,
        _ => Text::Refused,
    }
}

fn echo_of(outcome: &Outcome) -> String {
    match outcome {
        Outcome::Ran(Command::KeyboardQuit) => english(Text::Quit).to_owned(),
        Outcome::Ran(_) => String::new(),
        Outcome::Refused(command) => english(refusal(*command)).to_owned(),
        Outcome::Pending(keys) => fill(english(Text::Pending), &[("keys", keys)]),
        Outcome::Undefined(keys) => fill(english(Text::Undefined), &[("keys", keys)]),
        Outcome::Other(name) => fill(english(Text::NotReady), &[("command", name)]),
    }
}

impl App {
    #[must_use]
    pub fn new() -> App {
        App {
            buffer: Buffer::new(english(Text::ScratchName), english(Text::ScratchText)),
            ring: KillRing::new(),
            keymap: Keymap::emacs(),
            dispatcher: Dispatcher::new(),
            echo: String::new(),
            minibuffer: None,
        }
    }

    #[must_use]
    pub fn text(&self) -> String {
        self.buffer.document().rope().to_text()
    }

    #[must_use]
    pub fn echo(&self) -> &str {
        &self.echo
    }

    #[must_use]
    pub fn title(&self) -> String {
        fill(
            english(Text::Title),
            &[
                ("buffer", self.buffer.name()),
                ("app", english(Text::AppName)),
            ],
        )
    }

    #[must_use]
    pub fn mode_line(&self) -> String {
        let rope = self.buffer.document().rope();
        let point = self.buffer.point();
        let line = rope.line_of(point).unwrap_or(0).saturating_add(1);
        let column = rope.column_of(point).unwrap_or(0);
        fill(
            english(Text::ModeLine),
            &[
                ("buffer", self.buffer.name()),
                ("line", &line.to_string()),
                ("column", &column.to_string()),
                ("mode", english(Text::RMode)),
            ],
        )
    }

    pub fn press(&mut self, key: Key) {
        if self.minibuffer.is_some() {
            self.press_in_minibuffer(key);
            return;
        }
        let outcome = self
            .dispatcher
            .press(key, &self.keymap, &mut self.buffer, &mut self.ring);
        if matches!(&outcome, Outcome::Other(name) if name == prompt::EXTENDED_COMMAND) {
            self.open_extended_command();
        } else {
            self.echo = echo_of(&outcome);
        }
    }

    pub fn update(&mut self, message: Message) {
        match message {
            Message::Key(event) => {
                if let Some(key) = translate(&event) {
                    self.press(key);
                }
            }
        }
    }

    pub fn subscription(&self) -> Subscription<Message> {
        keyboard::listen().map(Message::Key)
    }

    #[must_use]
    pub fn theme(&self) -> Theme {
        Theme::custom(
            english(Text::AppName),
            Palette {
                background: BACKGROUND,
                text: TEXT,
                primary: ACCENT,
                success: ACCENT,
                warning: WARNING,
                danger: DANGER,
            },
        )
    }
}
