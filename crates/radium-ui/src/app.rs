use std::path::PathBuf;

use iced::theme::Palette;
use iced::{Point, Subscription, Task, Theme};
use iced::{event, keyboard, mouse, window};
use radium_buffer::buffer::Buffer;
use radium_buffer::kill_ring::KillRing;
use radium_command::command::Command;
use radium_command::dispatcher::{Dispatcher, Outcome};
use radium_files::FileSystem;
use radium_files::disk::DiskFiles;
use radium_files::memory::MemoryFiles;
use radium_keymap::key::Key;
use radium_keymap::keymap::Keymap;
use radium_minibuffer::minibuffer::Minibuffer;
use radium_mode::mode::Mode;
use radium_search::isearch::Isearch;
use radium_window::window::{Place, Window};

use crate::frame::FrameAction;
use crate::keys::translate;
use crate::strings::{Text, english, fill};
use crate::tokens::{ACCENT, BACKGROUND, DANGER, TEXT, WARNING};

mod buffers;
mod chrome;
mod comment;
mod dired;
mod goto;
mod indent;
mod isearch;
mod pointer;
mod project;
mod prompt;
mod replace;
mod scroll;
mod sexp;
mod view;
mod visits;

#[cfg(test)]
mod tests;

const APP_COMMANDS: [&str; 23] = [
    visits::FIND_FILE,
    visits::SAVE_BUFFER,
    buffers::WRITE_FILE,
    buffers::KILL_BUFFER,
    visits::SWITCH_TO_BUFFER,
    scroll::SCROLL_UP,
    scroll::SCROLL_DOWN,
    scroll::RECENTER,
    isearch::ISEARCH_FORWARD,
    isearch::ISEARCH_BACKWARD,
    goto::GOTO_LINE,
    indent::INDENT,
    project::PROJECT_FIND_FILE,
    dired::DIRED,
    comment::COMMENT_LINE,
    comment::COMMENT_DWIM,
    replace::QUERY_REPLACE,
    sexp::FORWARD_SEXP,
    sexp::BACKWARD_SEXP,
    sexp::MARK_SEXP,
    sexp::KILL_SEXP,
    sexp::BACKWARD_UP_LIST,
    sexp::DOWN_LIST,
];

#[derive(Debug, Clone)]
pub enum Message {
    Key(keyboard::Event),
    Window(window::Event),
    Frame(FrameAction),
    Wheel(mouse::ScrollDelta),
    Pointer(Point),
    Click,
    Release,
}

struct Visit {
    buffer: Buffer,
    path: Option<PathBuf>,
    saved: String,
    mode: Mode,
    window: Window,
}

impl Visit {
    fn modified(&self) -> bool {
        self.buffer.document().rope().to_text() != self.saved
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Purpose {
    Visit,
    Write,
}

enum Asking {
    Command,
    File(PathBuf, Purpose),
    Buffer,
    Kill,
    KillChanged(String),
    Line,
    ProjectFile(PathBuf),
    ReplaceFrom,
    ReplaceTo(String),
}

pub struct App {
    current: Visit,
    others: Vec<Visit>,
    ring: KillRing,
    keymap: Keymap,
    dispatcher: Dispatcher,
    echo: String,
    minibuffer: Option<Minibuffer>,
    asking: Asking,
    files: Box<dyn FileSystem>,
    directory: PathBuf,
    height: Option<f32>,
    place: Option<Place>,
    previous_place: Option<Place>,
    search: Option<Isearch>,
    last_search: Vec<u8>,
    pointer: Option<Point>,
    drag: Option<usize>,
    replace: Option<replace::Replace>,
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

fn scratch() -> Visit {
    let text = english(Text::ScratchText);
    Visit {
        buffer: Buffer::new(english(Text::ScratchName), text),
        path: None,
        saved: text.to_owned(),
        mode: Mode::R,
        window: Window::new(scroll::DEFAULT_ROWS),
    }
}

fn mode_name(mode: Mode) -> Text {
    match mode {
        Mode::R => Text::RMode,
        Mode::Toml => Text::TomlMode,
        Mode::Markdown => Text::MarkdownMode,
        Mode::Text => Text::TextMode,
        Mode::Directory => Text::DiredMode,
    }
}

fn echo_of(outcome: &Outcome) -> String {
    match outcome {
        Outcome::Ran(Command::KeyboardQuit) => english(Text::Quit).to_owned(),
        Outcome::Ran(_) => String::new(),
        Outcome::Refused(command) => english(refusal(*command)).to_owned(),
        Outcome::ReadOnly(_) => english(Text::ReadOnly).to_owned(),
        Outcome::Pending(keys) => fill(english(Text::Pending), &[("keys", keys)]),
        Outcome::Undefined(keys) => fill(english(Text::Undefined), &[("keys", keys)]),
        Outcome::Other(name) => fill(english(Text::NotReady), &[("command", name)]),
    }
}

impl App {
    #[must_use]
    pub fn new() -> App {
        App::with_files(Box::new(MemoryFiles::new()), PathBuf::new())
    }

    #[must_use]
    pub fn on_disk(directory: PathBuf) -> App {
        App::with_files(Box::new(DiskFiles), directory)
    }

    #[must_use]
    pub fn with_files(files: Box<dyn FileSystem>, directory: PathBuf) -> App {
        App {
            current: scratch(),
            others: Vec::new(),
            ring: KillRing::new(),
            keymap: Keymap::emacs(),
            dispatcher: Dispatcher::new(),
            echo: String::new(),
            minibuffer: None,
            asking: Asking::Command,
            files,
            directory,
            height: None,
            place: None,
            previous_place: None,
            search: None,
            last_search: Vec::new(),
            pointer: None,
            drag: None,
            replace: None,
        }
    }

    #[cfg(test)]
    pub(crate) fn files(&self) -> &dyn FileSystem {
        self.files.as_ref()
    }

    #[must_use]
    pub fn text(&self) -> String {
        self.current.buffer.document().rope().to_text()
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
                ("buffer", self.current.buffer.name()),
                ("app", english(Text::AppName)),
            ],
        )
    }

    #[must_use]
    pub fn mode_line(&self) -> String {
        let buffer = &self.current.buffer;
        let rope = buffer.document().rope();
        let point = buffer.point();
        let state = if self.current.modified() {
            english(Text::Modified)
        } else {
            english(Text::Unmodified)
        };
        let line = rope.line_of(point).unwrap_or(0).saturating_add(1);
        let column = rope.column_of(point).unwrap_or(0);
        fill(
            english(Text::ModeLine),
            &[
                ("state", state),
                ("buffer", buffer.name()),
                ("line", &line.to_string()),
                ("column", &column.to_string()),
                ("mode", english(mode_name(self.current.mode))),
            ],
        )
    }

    pub fn press(&mut self, key: Key) {
        self.previous_place = self.place.take();
        if let Some(minibuffer) = self.minibuffer.take() {
            self.press_in_minibuffer(minibuffer, key);
        } else if let Some(search) = self.search.take() {
            self.press_in_search(search, key);
        } else if !self.press_in_replace(key)
            && !self.press_in_dired(key)
            && !self.press_electric(key)
        {
            self.dispatch(key);
        }
        self.follow_point();
    }

    fn dispatch(&mut self, key: Key) {
        self.dispatcher
            .set_read_only(self.current.mode == Mode::Directory);
        let outcome =
            self.dispatcher
                .press(key, &self.keymap, &mut self.current.buffer, &mut self.ring);
        match outcome {
            Outcome::Other(name) => self.run_other(&name),
            outcome => self.echo = echo_of(&outcome),
        }
    }

    fn run_other(&mut self, name: &str) {
        if name != sexp::KILL_SEXP {
            self.dispatcher.forget();
        }
        match name {
            prompt::EXTENDED_COMMAND => self.open_extended_command(),
            visits::FIND_FILE => self.open_file_prompt(self.default_directory(), Purpose::Visit),
            buffers::WRITE_FILE => self.open_file_prompt(self.default_directory(), Purpose::Write),
            buffers::KILL_BUFFER => self.open_kill_buffer(),
            visits::SAVE_BUFFER => self.save(),
            visits::SWITCH_TO_BUFFER => self.open_switch_buffer(),
            scroll::SCROLL_UP | scroll::SCROLL_DOWN | scroll::RECENTER => self.scroll(name),
            isearch::ISEARCH_FORWARD => self.open_search(true),
            isearch::ISEARCH_BACKWARD => self.open_search(false),
            goto::GOTO_LINE => self.open_goto_line(),
            indent::INDENT => self.indent_for_tab(),
            project::PROJECT_FIND_FILE => self.open_project_file(),
            dired::DIRED => self.open_dired(self.default_directory()),
            comment::COMMENT_LINE => self.comment_line(),
            comment::COMMENT_DWIM => self.comment_dwim(),
            replace::QUERY_REPLACE => self.open_query_replace(),
            sexp::FORWARD_SEXP => self.move_over_expression(true),
            sexp::BACKWARD_SEXP => self.move_over_expression(false),
            sexp::MARK_SEXP => self.mark_expression(),
            sexp::KILL_SEXP => self.kill_expression(),
            sexp::BACKWARD_UP_LIST => self.move_by_group(sexp::Motion::Up),
            sexp::DOWN_LIST => self.move_by_group(sexp::Motion::Down),
            _ => self.echo = echo_of(&Outcome::Other(name.to_owned())),
        }
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Key(event) => {
                if let Some(key) = translate(&event) {
                    self.press(key);
                }
            }
            Message::Window(window::Event::Opened { size, .. } | window::Event::Resized(size)) => {
                self.height = Some(size.height);
                self.follow_point();
            }
            Message::Window(_) => {}
            Message::Wheel(delta) => self.wheel(delta),
            Message::Pointer(position) => self.pointer_moved(position),
            Message::Click => self.click(),
            Message::Release => self.drag = None,
            Message::Frame(action) => {
                return window::latest().and_then(move |id| crate::frame::task(id, action));
            }
        }
        Task::none()
    }

    pub fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            keyboard::listen().map(Message::Key),
            window::events().map(|(_, event)| Message::Window(event)),
            event::listen_with(pointer::released),
        ])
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
