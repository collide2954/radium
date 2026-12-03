use super::{Mode, mode_of};

#[test]
fn finds_the_mode_from_the_extension() {
    let pairs = [
        ("a.R", Mode::R),
        ("a.r", Mode::R),
        (".Rprofile", Mode::R),
        ("NAMESPACE", Mode::R),
        ("CITATION", Mode::R),
        ("pixi.toml", Mode::Toml),
        ("Cargo.TOML", Mode::Toml),
        ("README.md", Mode::Markdown),
        ("report.Rmd", Mode::Markdown),
        ("report.qmd", Mode::Markdown),
        ("notes.markdown", Mode::Markdown),
        ("DESCRIPTION", Mode::Text),
        ("a.txt", Mode::Text),
        ("a.", Mode::Text),
        ("", Mode::Text),
        ("a.toml.bak", Mode::Text),
    ];
    for (name, mode) in pairs {
        assert_eq!(mode_of(name), mode, "{name}");
    }
}
