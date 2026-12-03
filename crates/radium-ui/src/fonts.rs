use iced::Font;

#[cfg(test)]
mod tests;

pub const CODE: Font = Font::with_name("JetBrains Mono");
pub const INTERFACE: Font = Font::with_name("Inter");

pub const FILES: [&[u8]; 2] = [
    include_bytes!("../../../assets/fonts/JetBrainsMono-Regular.ttf"),
    include_bytes!("../../../assets/fonts/Inter-Regular.ttf"),
];
