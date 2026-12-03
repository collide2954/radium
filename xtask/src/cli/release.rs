use std::fs;
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use xtask::release::{
    Part, Version, civil_date, part_named, released_changelog, with_workspace_version,
    workspace_version,
};

use super::{failure, report, run, usage};

const MANIFEST: &str = "Cargo.toml";
const CHANGELOG: &str = "CHANGELOG.md";
const SECONDS_IN_DAY: u64 = 86_400;

fn today() -> Result<String, String> {
    let elapsed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| "the clock is before 1970".to_owned())?;
    Ok(civil_date(elapsed.as_secs() / SECONDS_IN_DAY))
}

fn read(path: &str) -> Result<String, String> {
    fs::read_to_string(path).map_err(|error| format!("cannot read {path}: {error}"))
}

fn write(path: &str, text: &str) -> Result<(), String> {
    fs::write(path, text).map_err(|error| format!("cannot write {path}: {error}"))
}

fn bump_files(part: Part) -> Result<Version, String> {
    let manifest = read(MANIFEST)?;
    let changelog = read(CHANGELOG)?;
    let version = workspace_version(&manifest)?.bumped(part);
    if part != Part::Patch {
        return Err(format!(
            "a minor or major bump needs the report of cargo xtask mutants {version}, which is not available yet"
        ));
    }
    let released = released_changelog(&changelog, version, &today()?)?;
    let changed = with_workspace_version(&manifest, version)?;
    write(CHANGELOG, &released)?;
    write(MANIFEST, &changed)?;
    Ok(version)
}

pub fn bump(name: &str) -> ExitCode {
    let Some(part) = part_named(name) else {
        return usage();
    };
    let version = match bump_files(part) {
        Ok(version) => version,
        Err(error) => return failure(&error),
    };
    if run("cargo", &["update", "--workspace", "--quiet"]) != ExitCode::SUCCESS {
        return failure("cannot update Cargo.lock");
    }
    report(&format!(
        "the version is {version}; commit it as chore(release): set version {version} and tag it v{version}"
    ));
    report("the mutation test of the changed code is not available yet");
    ExitCode::SUCCESS
}
