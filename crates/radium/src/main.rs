#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use radium_ui::app::App;
use radium_ui::fonts::{FILES, INTERFACE};
use radium_ui::frame::settings;

fn main() -> iced::Result {
    let directory = std::env::current_dir().unwrap_or_default();
    let boot = move || App::on_disk(directory.clone());
    FILES
        .into_iter()
        .fold(
            iced::application(boot, App::update, App::view),
            iced::Application::font,
        )
        .default_font(INTERFACE)
        .window(settings())
        .title(App::title)
        .subscription(App::subscription)
        .theme(App::theme)
        .run()
}
