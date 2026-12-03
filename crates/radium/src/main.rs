#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use radium_ui::app::App;

fn main() -> iced::Result {
    iced::application(App::new, App::update, App::view)
        .title(App::title)
        .subscription(App::subscription)
        .theme(App::theme)
        .run()
}
