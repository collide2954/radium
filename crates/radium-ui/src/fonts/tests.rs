use super::{CODE, FILES, INTERFACE};

#[test]
fn bundles_two_true_type_fonts() {
    for file in FILES {
        assert_eq!(file.get(..4), Some([0_u8, 1, 0, 0].as_slice()));
    }
    assert_eq!(CODE.family, iced::font::Family::Name("JetBrains Mono"));
    assert_eq!(INTERFACE.family, iced::font::Family::Name("Inter"));
}
