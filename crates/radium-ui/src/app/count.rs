use super::App;
use crate::app::case::is_word;
use crate::strings::{Text, english, fill};

#[cfg(test)]
mod tests;

pub const COUNT_WORDS_REGION: &str = "count-words-region";
pub const COUNT_WORDS: &str = "count-words";

fn line_count(text: &str) -> usize {
    let feeds = text.matches('\n').count();
    feeds + usize::from(!text.is_empty() && !text.ends_with('\n'))
}

fn word_count(text: &str) -> usize {
    let mut count = 0;
    let mut inside = false;
    for letter in text.chars() {
        let word = is_word(letter);
        count += usize::from(word && !inside);
        inside = word;
    }
    count
}

fn counted(amount: usize, one: Text, many: Text) -> String {
    let template = if amount == 1 { one } else { many };
    fill(english(template), &[("count", &amount.to_string())])
}

fn summary(part: Text, text: &str) -> String {
    let characters = text.chars().count();
    fill(
        english(Text::CountSummary),
        &[
            ("part", english(part)),
            (
                "lines",
                &counted(line_count(text), Text::OneLine, Text::Lines),
            ),
            (
                "words",
                &counted(word_count(text), Text::OneWord, Text::Words),
            ),
            (
                "characters",
                &counted(characters, Text::OneCharacter, Text::Characters),
            ),
        ],
    )
}

impl App {
    fn region_text(&self) -> Option<String> {
        let buffer = &self.current.buffer;
        let mark = buffer.mark()?;
        let point = buffer.point();
        let text = self.text();
        Some(
            text.get(mark.min(point)..mark.max(point))
                .unwrap_or("")
                .to_owned(),
        )
    }

    pub(super) fn count_words_region(&mut self) {
        self.echo = match self.region_text() {
            Some(text) => summary(Text::RegionPart, &text),
            None => english(Text::NoMark).to_owned(),
        };
    }

    pub(super) fn count_words(&mut self) {
        let active = self.current.buffer.active();
        self.echo = match self.region_text().filter(|_| active) {
            Some(text) => summary(Text::RegionPart, &text),
            None => summary(Text::BufferPart, &self.text()),
        };
    }
}
