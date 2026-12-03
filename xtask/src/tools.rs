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

pub const VERUS_RELEASE: &str = "0.2026.11.22.1ce6a59";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VerusArchive {
    pub platform: &'static str,
    pub sha256: &'static str,
}

impl VerusArchive {
    #[must_use]
    pub fn folder(self) -> String {
        format!("{ROOT}/verus/verus-{}", self.platform)
    }

    #[must_use]
    pub fn file(self) -> String {
        format!("{ROOT}/verus/{}", self.name())
    }

    #[must_use]
    pub fn url(self) -> String {
        format!(
            "https://github.com/verus-lang/verus/releases/download/release%2F{VERUS_RELEASE}/{}",
            self.name()
        )
    }

    fn name(self) -> String {
        format!("verus-{VERUS_RELEASE}-{}.zip", self.platform)
    }
}

const VERUS_ARCHIVES: [(&str, &str, VerusArchive); 4] = [
    (
        "linux",
        "x86_64",
        VerusArchive {
            platform: "x86-linux",
            sha256: "c955d5958877f4f907cce80aa996d4239a481984829d82e325938c7bf242b0db",
        },
    ),
    (
        "windows",
        "x86_64",
        VerusArchive {
            platform: "x86-win",
            sha256: "3e7d238871baf6fe90d4fa978ee2fdf99f2f4589b198e3eeb1f2ddc7038f08a5",
        },
    ),
    (
        "macos",
        "aarch64",
        VerusArchive {
            platform: "arm64-macos",
            sha256: "8efd216b6d104bfa4fe946373fe7d260ad0db613c2c71d074744f1c91eda1e4d",
        },
    ),
    (
        "macos",
        "x86_64",
        VerusArchive {
            platform: "x86-macos",
            sha256: "9833442c8d402f329a1ea2cff0117e77e04009031260d6c88b8c771df1b69982",
        },
    ),
];

#[must_use]
pub fn verus_archive(os: &str, arch: &str) -> Option<VerusArchive> {
    VERUS_ARCHIVES
        .iter()
        .find(|(system, machine, _)| *system == os && *machine == arch)
        .map(|(_, _, archive)| *archive)
}
