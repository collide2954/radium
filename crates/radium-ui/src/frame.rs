use iced::mouse;
use iced::widget::canvas::{self, Frame, Geometry, Path, Stroke};
use iced::window::{self, Direction};
use iced::{Color, Point, Rectangle, Renderer, Task, Theme};

#[cfg(test)]
mod tests;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Control {
    Minimize,
    Maximize,
    Close,
}

#[derive(Debug, Clone, Copy)]
pub enum FrameAction {
    Drag,
    ToggleMaximize,
    Press(Control),
    Resize(Direction),
}

pub const CONTROLS: [Control; 3] = [Control::Minimize, Control::Maximize, Control::Close];

#[cfg(target_os = "macos")]
pub const NATIVE_CONTROLS: bool = true;
#[cfg(not(target_os = "macos"))]
pub const NATIVE_CONTROLS: bool = false;

#[cfg(target_os = "macos")]
#[must_use]
pub fn settings() -> window::Settings {
    window::Settings {
        platform_specific: window::settings::PlatformSpecific {
            title_hidden: true,
            titlebar_transparent: true,
            fullsize_content_view: true,
        },
        ..window::Settings::default()
    }
}

#[cfg(target_os = "windows")]
#[must_use]
pub fn settings() -> window::Settings {
    window::Settings {
        decorations: false,
        platform_specific: window::settings::PlatformSpecific {
            undecorated_shadow: true,
            ..window::settings::PlatformSpecific::default()
        },
        ..window::Settings::default()
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
#[must_use]
pub fn settings() -> window::Settings {
    window::Settings {
        decorations: false,
        ..window::Settings::default()
    }
}

pub fn task<T: Send + 'static>(id: window::Id, action: FrameAction) -> Task<T> {
    match action {
        FrameAction::Drag => window::drag(id),
        FrameAction::ToggleMaximize | FrameAction::Press(Control::Maximize) => {
            window::toggle_maximize(id)
        }
        FrameAction::Press(Control::Minimize) => window::minimize(id, true),
        FrameAction::Press(Control::Close) => window::close(id),
        FrameAction::Resize(direction) => window::drag_resize(id, direction),
    }
}

#[must_use]
pub fn strokes(control: Control, size: f32) -> Vec<(Point, Point)> {
    let low = size * 0.25;
    let high = size * 0.75;
    let middle = size * 0.5;
    match control {
        Control::Minimize => vec![(Point::new(low, middle), Point::new(high, middle))],
        Control::Maximize => vec![
            (Point::new(low, low), Point::new(high, low)),
            (Point::new(high, low), Point::new(high, high)),
            (Point::new(high, high), Point::new(low, high)),
            (Point::new(low, high), Point::new(low, low)),
        ],
        Control::Close => vec![
            (Point::new(low, low), Point::new(high, high)),
            (Point::new(high, low), Point::new(low, high)),
        ],
    }
}

pub struct Icon {
    pub control: Control,
    pub color: Color,
}

impl<Message> canvas::Program<Message> for Icon {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let stroke = Stroke::default().with_color(self.color).with_width(1.0);
        for (from, to) in strokes(self.control, bounds.width.min(bounds.height)) {
            frame.stroke(&Path::line(from, to), stroke);
        }
        vec![frame.into_geometry()]
    }
}
