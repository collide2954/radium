use radium_mode::mode::Mode;

use super::App;
use crate::strings::{Text, english};

#[cfg(test)]
mod tests;

pub const KILL_WHOLE_LINE: &str = "kill-whole-line";

fn line_with_feed(text: &str, point: usize) -> (usize, usize) {
    let start = text
        .get(..point)
        .and_then(|head| head.rfind('\n'))
        .map_or(0, |feed| feed + 1);
    let end = text
        .get(point..)
        .and_then(|tail| tail.find('\n'))
        .map_or(text.len(), |feed| point + feed + 1);
    (start, end)
}

impl App {
    fn refuse_kill(&mut self, reason: Text) {
        self.dispatcher.forget();
        english(reason).clone_into(&mut self.echo);
    }

    pub(super) fn kill_whole_line(&mut self) {
        if self.current.mode == Mode::Directory {
            self.refuse_kill(Text::ReadOnly);
            return;
        }
        let (start, end) = line_with_feed(&self.text(), self.current.buffer.point());
        if start == end {
            self.refuse_kill(Text::EndOfBuffer);
            return;
        }
        let killed = self.current.buffer.kill_span(start, end);
        let _kept = self.dispatcher.keep_window_kill(killed, &mut self.ring);
    }
}
