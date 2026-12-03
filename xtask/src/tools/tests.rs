use super::{CARGO_TOOLS, install_arguments, program, verus_archive};

#[test]
fn pins_each_cargo_tool() {
    for tool in CARGO_TOOLS {
        assert!(tool.name.starts_with("cargo-"));
        assert_eq!(tool.version.split('.').count(), 3, "{}", tool.name);
    }
}

#[test]
fn names_the_program_of_a_tool_for_each_system() {
    assert_eq!(program("cargo-deny", false), ".tools/bin/cargo-deny");
    assert_eq!(program("cargo-deny", true), ".tools/bin/cargo-deny.exe");
}

#[test]
fn gives_the_install_arguments_of_a_tool() {
    let tool = CARGO_TOOLS[0];
    let expected = vec![
        "install".to_owned(),
        "--locked".to_owned(),
        "--root".to_owned(),
        ".tools".to_owned(),
        format!("{}@{}", tool.name, tool.version),
    ];
    assert_eq!(install_arguments(tool), expected);
}

#[test]
fn finds_the_verus_archive_of_each_platform() {
    let linux = verus_archive("linux", "x86_64").unwrap();
    assert_eq!(linux.folder(), ".tools/verus/verus-x86-linux");
    assert_eq!(
        linux.file(),
        ".tools/verus/verus-0.2026.11.22.1ce6a59-x86-linux.zip"
    );
    assert_eq!(
        linux.url(),
        "https://github.com/verus-lang/verus/releases/download/release%2F0.2026.11.22.1ce6a59/verus-0.2026.11.22.1ce6a59-x86-linux.zip"
    );
    assert_eq!(linux.sha256.len(), 64);
    let windows = verus_archive("windows", "x86_64").unwrap();
    assert_eq!(windows.folder(), ".tools/verus/verus-x86-win");
    let apple = verus_archive("macos", "aarch64").unwrap();
    assert_eq!(apple.folder(), ".tools/verus/verus-arm64-macos");
    let intel = verus_archive("macos", "x86_64").unwrap();
    assert_eq!(intel.folder(), ".tools/verus/verus-x86-macos");
    assert_eq!(verus_archive("linux", "aarch64"), None);
    assert_eq!(verus_archive("freebsd", "x86_64"), None);
}
