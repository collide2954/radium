use super::{CARGO_TOOLS, install_arguments, program, verus_folder};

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
fn finds_the_verus_folder_of_each_platform() {
    assert_eq!(
        verus_folder("linux", "x86_64").as_deref(),
        Some(".tools/verus/verus-x86-linux")
    );
    assert_eq!(
        verus_folder("windows", "x86_64").as_deref(),
        Some(".tools/verus/verus-x86-win")
    );
    assert_eq!(
        verus_folder("macos", "aarch64").as_deref(),
        Some(".tools/verus/verus-arm64-macos")
    );
    assert_eq!(verus_folder("freebsd", "x86_64"), None);
    assert_eq!(verus_folder("linux", "riscv64"), None);
}
