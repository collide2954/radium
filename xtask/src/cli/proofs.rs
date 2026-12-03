use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use xtask::{sha256, tools, verus};

use super::gates::cargo_with;
use super::{failure, metadata, report, run};

fn archive() -> Result<tools::VerusArchive, ExitCode> {
    tools::verus_archive(std::env::consts::OS, std::env::consts::ARCH)
        .ok_or_else(|| failure("Verus has no release for this platform"))
}

pub fn install_verus() -> ExitCode {
    let archive = match archive() {
        Ok(archive) => archive,
        Err(code) => return code,
    };
    if PathBuf::from(archive.folder()).exists() {
        return ExitCode::SUCCESS;
    }
    let file = archive.file();
    if let Err(error) = fs::create_dir_all(format!("{}/verus", tools::ROOT)) {
        return failure(&format!("cannot make the Verus folder: {error}"));
    }
    report(&format!("download Verus {}", tools::VERUS_RELEASE));
    if run("curl", &["-fsSL", "-o", &file, &archive.url()]) != ExitCode::SUCCESS {
        return failure("cannot download Verus");
    }
    let bytes = match fs::read(&file) {
        Ok(bytes) => bytes,
        Err(error) => return failure(&format!("cannot read {file}: {error}")),
    };
    let found = sha256::hex(&sha256::digest(&bytes));
    if found != archive.sha256 {
        return failure(&format!(
            "{file} has the SHA-256 {found}, but {} is necessary",
            archive.sha256
        ));
    }
    let folder = format!("{}/verus", tools::ROOT);
    let unpacked = if cfg!(target_os = "linux") {
        run("unzip", &["-q", "-o", &file, "-d", &folder])
    } else {
        run(&archive_tool(), &["-xf", &file, "-C", &folder])
    };
    if unpacked != ExitCode::SUCCESS {
        return failure("cannot unpack Verus");
    }
    if fs::remove_file(&file).is_err() {
        report(&format!("cannot remove {file}"));
    }
    ExitCode::SUCCESS
}

fn archive_tool() -> String {
    if !cfg!(windows) {
        return "tar".to_owned();
    }
    let system = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".to_owned());
    format!("{system}\\System32\\tar.exe")
}

pub fn verus() -> ExitCode {
    let packages = match metadata() {
        Ok(metadata) => verus::verified_packages(&metadata),
        Err(error) => return failure(&error),
    };
    if packages.is_empty() {
        report("verus: no crate has verify = true in [package.metadata.verus]");
        return ExitCode::SUCCESS;
    }
    let archive = match archive() {
        Ok(archive) => archive,
        Err(code) => return code,
    };
    let folder = PathBuf::from(archive.folder());
    if !folder.exists() {
        return failure(&format!(
            "Verus is not in {}; run cargo xtask tools",
            folder.display()
        ));
    }
    let mut arguments = vec!["verus", "verify"];
    for package in &packages {
        arguments.extend(["--package", package]);
    }
    cargo_with(&arguments, &[folder])
}
