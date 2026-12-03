use iced::Color;
use radium_face::Face;

use super::{ACCENT, BACKGROUND, MUTED, ON_ACCENT, SURFACE, TEXT, face_color};

const FACES: [Face; 13] = [
    Face::Default,
    Face::Keyword,
    Face::Constant,
    Face::Number,
    Face::String,
    Face::Comment,
    Face::Operator,
    Face::Delimiter,
    Face::Function,
    Face::Parameter,
    Face::Key,
    Face::Heading,
    Face::Error,
];

fn channel(value: f32) -> f32 {
    if value <= 0.040_45 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

fn luminance(color: Color) -> f32 {
    0.2126 * channel(color.r) + 0.7152 * channel(color.g) + 0.0722 * channel(color.b)
}

fn contrast(front: Color, back: Color) -> f32 {
    let (light, dark) = {
        let (one, two) = (luminance(front), luminance(back));
        if one > two { (one, two) } else { (two, one) }
    };
    (light + 0.05) / (dark + 0.05)
}

#[test]
fn gives_each_face_a_readable_color() {
    for face in FACES {
        let ratio = contrast(face_color(face), BACKGROUND);
        assert!(ratio >= 3.0, "{face:?} has the contrast {ratio}");
    }
}

#[test]
fn keeps_the_text_and_the_accent_readable() {
    assert!(contrast(TEXT, BACKGROUND) >= 7.0);
    assert!(contrast(TEXT, SURFACE) >= 7.0);
    assert!(contrast(MUTED, BACKGROUND) >= 4.5);
    assert!(contrast(ACCENT, BACKGROUND) >= 7.0);
    assert!(contrast(ON_ACCENT, ACCENT) >= 7.0);
}
