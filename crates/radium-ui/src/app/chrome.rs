use iced::mouse::Interaction;
use iced::widget::{Space, button, canvas, column, container, mouse_area, row, stack, text};
use iced::window::Direction;
use iced::{Background, Element, Length, Theme};

use super::{App, Message};
use crate::frame::{CONTROLS, Control, FrameAction, Icon, NATIVE_CONTROLS};
use crate::tokens::{
    CONTROL_WIDTH, DANGER, EDGE, ICON_SIZE, INTERFACE_SIZE, MUTED, RAISED, SPACE_MEDIUM, TEXT,
    TITLE_BAR_HEIGHT, TRAFFIC_LIGHTS,
};

#[cfg(test)]
mod tests;

pub(super) fn control_style(control: Control, status: button::Status) -> button::Style {
    let active = matches!(status, button::Status::Hovered | button::Status::Pressed);
    let background = match (control, active) {
        (_, false) => None,
        (Control::Close, true) => Some(Background::Color(DANGER)),
        (_, true) => Some(Background::Color(RAISED)),
    };
    button::Style {
        background,
        text_color: TEXT,
        ..button::Style::default()
    }
}

fn control_button(control: Control) -> Element<'static, Message> {
    let icon = canvas(Icon {
        control,
        color: TEXT,
    })
    .width(ICON_SIZE)
    .height(ICON_SIZE);
    button(container(icon).center(Length::Fill))
        .width(CONTROL_WIDTH)
        .height(Length::Fill)
        .padding(0)
        .style(move |_theme: &Theme, status| control_style(control, status))
        .on_press(Message::Frame(FrameAction::Press(control)))
        .into()
}

fn edge(width: Length, height: Length, direction: Direction) -> Element<'static, Message> {
    let interaction = match direction {
        Direction::North | Direction::South => Interaction::ResizingVertically,
        Direction::East | Direction::West => Interaction::ResizingHorizontally,
        Direction::NorthWest | Direction::SouthEast => Interaction::ResizingDiagonallyDown,
        Direction::NorthEast | Direction::SouthWest => Interaction::ResizingDiagonallyUp,
    };
    mouse_area(Space::new().width(width).height(height))
        .on_press(Message::Frame(FrameAction::Resize(direction)))
        .interaction(interaction)
        .into()
}

fn border(west: Direction, middle: Direction, east: Direction) -> Element<'static, Message> {
    let corner = |direction| edge(Length::Fixed(EDGE), Length::Fixed(EDGE), direction);
    row![
        corner(west),
        edge(Length::Fill, Length::Fixed(EDGE), middle),
        corner(east)
    ]
    .into()
}

pub(super) fn edges() -> Element<'static, Message> {
    let side = |direction| edge(Length::Fixed(EDGE), Length::Fill, direction);
    let middle = row![
        side(Direction::West),
        Space::new().width(Length::Fill),
        side(Direction::East)
    ]
    .height(Length::Fill);
    column![
        border(Direction::NorthWest, Direction::North, Direction::NorthEast),
        middle,
        border(Direction::SouthWest, Direction::South, Direction::SouthEast)
    ]
    .into()
}

impl App {
    pub(super) fn title_bar(&self) -> Element<'_, Message> {
        let leading = if NATIVE_CONTROLS { TRAFFIC_LIGHTS } else { 0.0 };
        let title = container(text(self.title()).size(INTERFACE_SIZE).color(MUTED))
            .padding([0.0, SPACE_MEDIUM])
            .center_y(Length::Fill)
            .width(Length::Fill);
        let handle = mouse_area(title)
            .on_press(Message::Frame(FrameAction::Drag))
            .on_double_click(Message::Frame(FrameAction::ToggleMaximize));
        let mut bar = row![Space::new().width(leading), handle];
        if !NATIVE_CONTROLS {
            bar = bar.extend(CONTROLS.into_iter().map(control_button));
        }
        container(bar)
            .height(TITLE_BAR_HEIGHT)
            .width(Length::Fill)
            .style(super::view::surface)
            .into()
    }
}

pub(super) fn framed(content: Element<'_, Message>) -> Element<'_, Message> {
    if NATIVE_CONTROLS {
        content
    } else {
        stack![content, edges()].into()
    }
}
