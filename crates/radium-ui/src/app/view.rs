use iced::widget::text::Span;
use iced::widget::{column, container, rich_text, scrollable, span, text};
use iced::{Background, Element, Font, Length};
use radium_syntax::highlight::highlight;
use radium_syntax::parser::parse;

use super::{App, Message};
use crate::layout::{Piece, layout};
use crate::tokens::{
    ACCENT, BACKGROUND, CODE_SIZE, INTERFACE_SIZE, MUTED, ON_ACCENT, SPACE_MEDIUM, SPACE_SMALL,
    SURFACE, TEXT, face_color,
};

fn piece_span(piece: Piece) -> Span<'static, (), Font> {
    let shown = span(piece.text);
    if piece.point {
        shown.color(ON_ACCENT).background(ACCENT)
    } else {
        shown.color(face_color(piece.face))
    }
}

fn line_view(pieces: Vec<Piece>) -> Element<'static, Message> {
    let spans: Vec<Span<'static, (), Font>> = if pieces.is_empty() {
        vec![span(" ")]
    } else {
        pieces.into_iter().map(piece_span).collect()
    };
    rich_text(spans)
        .font(Font::MONOSPACE)
        .size(CODE_SIZE)
        .into()
}

pub(super) fn surface(_theme: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(SURFACE)),
        ..container::Style::default()
    }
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
        let runs = highlight(&parse(&content));
        let lines = layout(&content, &runs, self.buffer.point());
        let body = column(lines.into_iter().map(line_view));
        let editor = container(scrollable(body).height(Length::Fill))
            .padding(SPACE_MEDIUM)
            .width(Length::Fill)
            .height(Length::Fill);
        let mode = container(text(self.mode_line()).size(INTERFACE_SIZE).color(TEXT))
            .padding([SPACE_SMALL, SPACE_MEDIUM])
            .width(Length::Fill)
            .style(surface);
        let echo = container(text(self.echo.clone()).size(INTERFACE_SIZE).color(MUTED))
            .padding([SPACE_SMALL, SPACE_MEDIUM])
            .width(Length::Fill);
        container(column![editor, mode, echo])
            .width(Length::Fill)
            .height(Length::Fill)
            .style(backdrop)
            .into()
    }
}
