use iced::widget::text::Span;
use iced::widget::{column, container, mouse_area, rich_text, span, text};
use iced::{Background, Element, Font, Length, mouse};
use radium_mode::highlight::highlight;
use radium_search::isearch::Isearch;

use super::chrome::framed;
use super::{App, Message};
use crate::fonts::{CODE, INTERFACE};
use crate::layout::{Piece, Shade, Shades, layout};
use crate::tokens::{
    ACCENT, BACKGROUND, CODE_SIZE, INTERFACE_SIZE, LAZY, MATCH, MUTED, ON_ACCENT, REGION,
    SPACE_MEDIUM, SPACE_SMALL, SURFACE, TEXT, face_color,
};

fn piece_span(piece: Piece) -> Span<'static, (), Font> {
    let shown = span(piece.text);
    if piece.point {
        shown.color(ON_ACCENT).background(ACCENT)
    } else {
        let colored = shown.color(face_color(piece.face));
        match piece.shade {
            Shade::Plain => colored,
            Shade::Region => colored.background(REGION),
            Shade::Lazy => colored.background(LAZY),
            Shade::Found => colored.color(TEXT).background(MATCH),
        }
    }
}

fn line_view(pieces: Vec<Piece>) -> Element<'static, Message> {
    let spans: Vec<Span<'static, (), Font>> = if pieces.is_empty() {
        vec![span(" ")]
    } else {
        pieces.into_iter().map(piece_span).collect()
    };
    rich_text(spans).font(CODE).size(CODE_SIZE).into()
}

pub(super) fn surface(_theme: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(SURFACE)),
        ..container::Style::default()
    }
}

pub(super) fn chosen(_theme: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(SURFACE)),
        text_color: Some(ACCENT),
        ..container::Style::default()
    }
}

fn candidate_view((name, selected): (String, bool)) -> Element<'static, Message> {
    let row = container(text(name).size(INTERFACE_SIZE).font(CODE))
        .padding([0.0, SPACE_MEDIUM])
        .width(Length::Fill);
    if selected {
        row.style(chosen).into()
    } else {
        row.into()
    }
}

fn prompt_view(line: String) -> Element<'static, Message> {
    let spans: Vec<Span<'static, (), Font>> = vec![
        span(line).color(TEXT),
        span(" ").color(ON_ACCENT).background(ACCENT),
    ];
    rich_text(spans).font(INTERFACE).size(INTERFACE_SIZE).into()
}

pub(super) fn backdrop(_theme: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(BACKGROUND)),
        ..container::Style::default()
    }
}

impl App {
    #[must_use]
    pub fn view(&self) -> Element<'_, Message> {
        let content = self.text();
        let runs = highlight(self.current.mode, &content);
        let buffer = &self.current.buffer;
        let shades = Shades {
            found: self
                .search
                .as_ref()
                .and_then(Isearch::span)
                .or_else(|| self.replace.as_ref().map(super::replace::Replace::span)),
            lazy: self.lazy_matches(),
            region: buffer
                .region()
                .filter(|_| buffer.active())
                .map(|span| (span.start(), span.end())),
        };
        let lines = layout(&content, &runs, buffer.point(), &shades);
        let shown = lines
            .into_iter()
            .skip(self.top_line())
            .take(self.rows())
            .map(line_view);
        let page = container(column(shown))
            .clip(true)
            .padding(SPACE_MEDIUM)
            .width(Length::Fill)
            .height(Length::Fill);
        let editor = mouse_area(page)
            .on_scroll(Message::Wheel)
            .on_move(Message::Pointer)
            .on_press(Message::Click)
            .interaction(mouse::Interaction::Text);
        let mode = container(text(self.mode_line()).size(INTERFACE_SIZE).color(TEXT))
            .padding([SPACE_SMALL, SPACE_MEDIUM])
            .width(Length::Fill)
            .style(surface);
        let message: Element<'_, Message> = match (self.prompt_line(), self.search_line()) {
            (Some(line), _) => prompt_view(line),
            (None, Some(line)) => text(line).size(INTERFACE_SIZE).color(TEXT).into(),
            (None, None) => text(self.echo.clone())
                .size(INTERFACE_SIZE)
                .color(MUTED)
                .into(),
        };
        let echo = container(message)
            .padding([SPACE_SMALL, SPACE_MEDIUM])
            .width(Length::Fill);
        let candidates = column(self.shown_candidates().into_iter().map(candidate_view));
        let content = container(column![self.title_bar(), editor, mode, candidates, echo])
            .width(Length::Fill)
            .height(Length::Fill)
            .style(backdrop);
        framed(content.into())
    }
}
