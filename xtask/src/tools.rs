#[cfg(test)]
mod tests;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CargoTool {
    pub name: &'static str,
    pub version: &'static str,
}

pub const CARGO_TOOLS: [CargoTool; 3] = [
    CargoTool {
        name: "cargo-deny",
        version: "0.22.2",
    },
    CargoTool {
        name: "cargo-machete",
        version: "0.10.1",
    },
    CargoTool {
        name: "cargo-llvm-cov",
        version: "0.9.2",
    },
];

pub const ROOT: &str = ".tools";

#[must_use]
pub fn program(name: &str, windows: bool) -> String {
    let suffix = if windows { ".exe" } else { "" };
    format!("{ROOT}/bin/{name}{suffix}")
}

#[must_use]
pub fn install_arguments(tool: CargoTool) -> Vec<String> {
    vec![
        "install".to_owned(),
        "--locked".to_owned(),
        "--root".to_owned(),
        ROOT.to_owned(),
        format!("{}@{}", tool.name, tool.version),
    ]
}

#[must_use]
pub fn verus_folder(os: &str, arch: &str) -> Option<String> {
    let os = match os {
        "windows" => "win",
        "macos" => "macos",
        "linux" => "linux",
        _ => return None,
    };
    let arch = match arch {
        "x86_64" => "x86",
        "aarch64" => "arm64",
        _ => return None,
    };
    Some(format!("{ROOT}/verus/verus-{arch}-{os}"))
}
