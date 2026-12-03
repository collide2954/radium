use iced::Color;
use radium_face::Face;

pub const BACKGROUND: Color = Color::from_rgb8(0x1C, 0x1F, 0x23);
pub const SURFACE: Color = Color::from_rgb8(0x26, 0x2A, 0x2F);
pub const RAISED: Color = Color::from_rgb8(0x33, 0x38, 0x3F);
pub const TEXT: Color = Color::from_rgb8(0xD8, 0xDE, 0xE4);
pub const MUTED: Color = Color::from_rgb8(0x8B, 0x94, 0x9E);
pub const ACCENT: Color = Color::from_rgb8(0x6E, 0xE7, 0xA8);
pub const ON_ACCENT: Color = Color::from_rgb8(0x10, 0x14, 0x12);
pub const WARNING: Color = Color::from_rgb8(0xF2, 0xC1, 0x4E);
pub const DANGER: Color = Color::from_rgb8(0xFF, 0x6B, 0x6B);
pub const MATCH: Color = Color::from_rgb8(0x5C, 0x4A, 0x1F);
pub const LAZY: Color = Color::from_rgb8(0x3D, 0x35, 0x24);
pub const REGION: Color = Color::from_rgb8(0x2E, 0x4A, 0x3F);

pub const CODE_SIZE: f32 = 14.0;
pub const CODE_ADVANCE: f32 = 0.6;
pub const LINE_FACTOR: f32 = 1.3;
pub const INTERFACE_SIZE: f32 = 13.0;
pub const SPACE_SMALL: f32 = 4.0;
pub const SPACE_MEDIUM: f32 = 8.0;
pub const TITLE_BAR_HEIGHT: f32 = 32.0;
pub const CONTROL_WIDTH: f32 = 46.0;
pub const ICON_SIZE: f32 = 16.0;
pub const TRAFFIC_LIGHTS: f32 = 72.0;
pub const EDGE: f32 = 4.0;

#[must_use]
pub fn face_color(face: Face) -> Color {
    match face {
        Face::Default => TEXT,
        Face::Keyword | Face::Key => Color::from_rgb8(0x8F, 0xB8, 0xFF),
        Face::Constant | Face::Number => Color::from_rgb8(0xF2, 0xA6, 0x5A),
        Face::String => Color::from_rgb8(0xE6, 0xC0, 0x7B),
        Face::Comment => Color::from_rgb8(0x6B, 0x73, 0x7C),
        Face::Operator => Color::from_rgb8(0xB4, 0xBC, 0xC4),
        Face::Delimiter => MUTED,
        Face::Function => Color::from_rgb8(0x7F, 0xD4, 0xE8),
        Face::Parameter => Color::from_rgb8(0xF0, 0xB6, 0xC8),
        Face::Heading => ACCENT,
        Face::Error => DANGER,
    }
}

#[cfg(test)]
mod tests;
