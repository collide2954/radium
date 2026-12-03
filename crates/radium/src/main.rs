#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use radium_ui::app::App;
use radium_ui::fonts::{FILES, INTERFACE};

fn main() -> iced::Result {
    FILES
        .into_iter()
        .fold(
            iced::application(App::new, App::update, App::view),
            iced::Application::font,
        )
        .default_font(INTERFACE)
        .title(App::title)
        .subscription(App::subscription)
        .theme(App::theme)
        .run()
}
