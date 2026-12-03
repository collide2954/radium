use std::ffi::OsString;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, ExitCode};

use xtask::{coverage, json, tools, verus};

use super::{check_dependencies, check_files, failure, metadata, report, run};

type Step = (&'static str, fn() -> ExitCode);

const COVERAGE_REPORT: &str = "target/coverage.json";
const NOT_MEASURED: &str = r"(xtask[\\/]src[\\/](main\.rs|cli)|src[\\/]main\.rs$)";

const COMMIT_STEPS: [Step; 5] = [
    ("format", || run("cargo", &["fmt", "--all", "--check"])),
    ("comments and sizes", || check_files(&[])),
    ("dependency allowlist", check_dependencies),
    ("clippy", || {
        run(
            "cargo",
            &[
                "clippy",
                "--quiet",
                "--workspace",
                "--all-targets",
                "--",
                "-D",
                "warnings",
            ],
        )
    }),
    ("tests", || {
        run("cargo", &["test", "--quiet", "--workspace"])
    }),
];

const PUSH_STEPS: [Step; 4] = [
    ("proofs", verus),
    ("coverage", coverage),
    ("licenses and advisories", || {
        with_tools(&["deny", "--log-level", "error", "check"])
    }),
    ("unused dependencies", || {
        run(&tools::program("cargo-machete", cfg!(windows)), &[])
    }),
];

fn gate(name: &str, steps: &[Step]) -> ExitCode {
    for (label, step) in steps {
        report(&format!("{name}: {label}"));
        if step() != ExitCode::SUCCESS {
            return failure(&format!("{name}: {label} failed"));
        }
    }
    report(&format!("{name}: all checks pass"));
    ExitCode::SUCCESS
}

pub fn pre_commit() -> ExitCode {
    gate("pre-commit", &COMMIT_STEPS)
}

pub fn pre_push() -> ExitCode {
    gate("pre-push", &PUSH_STEPS)
}

pub fn ci() -> ExitCode {
    let steps: Vec<Step> = COMMIT_STEPS.into_iter().chain(PUSH_STEPS).collect();
    gate("ci", &steps)
}

pub fn install_tools() -> ExitCode {
    for tool in tools::CARGO_TOOLS {
        if PathBuf::from(tools::program(tool.name, cfg!(windows))).exists() {
            continue;
        }
        let arguments = tools::install_arguments(tool);
        let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
        if run("cargo", &arguments) != ExitCode::SUCCESS {
            return failure(&format!("cannot install {} {}", tool.name, tool.version));
        }
    }
    ExitCode::SUCCESS
}

fn tool_path(extra: &[PathBuf]) -> Result<OsString, String> {
    let root = std::env::current_dir()
        .map_err(|error| format!("cannot read the current folder: {error}"))?;
    let path = std::env::var_os("PATH").unwrap_or_default();
    let folders = extra
        .iter()
        .map(|folder| root.join(folder))
        .chain(std::iter::once(root.join(tools::ROOT).join("bin")))
        .chain(std::env::split_paths(&path));
    std::env::join_paths(folders).map_err(|error| format!("cannot make PATH: {error}"))
}

fn cargo_with(arguments: &[&str], extra: &[PathBuf]) -> ExitCode {
    let path = match tool_path(extra) {
        Ok(path) => path,
        Err(error) => return failure(&error),
    };
    match Command::new("cargo")
        .args(arguments)
        .env("PATH", path)
        .status()
    {
        Ok(status) if status.success() => ExitCode::SUCCESS,
        Ok(_) => failure("if a tool is missing, run cargo xtask tools"),
        Err(error) => failure(&format!("cannot start cargo: {error}")),
    }
}

fn with_tools(arguments: &[&str]) -> ExitCode {
    cargo_with(arguments, &[])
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
    let Some(folder) = tools::verus_folder(std::env::consts::OS, std::env::consts::ARCH) else {
        return failure("Verus has no release for this platform");
    };
    let folder = PathBuf::from(folder);
    if !folder.exists() {
        return failure(&format!(
            "Verus is not in {}; read docs/adr for the Verus release",
            folder.display()
        ));
    }
    let mut arguments = vec!["verus", "verify"];
    for package in &packages {
        arguments.extend(["--package", package]);
    }
    cargo_with(&arguments, &[folder])
}

pub fn coverage() -> ExitCode {
    let measured = with_tools(&[
        "llvm-cov",
        "--quiet",
        "--workspace",
        "--json",
        "--summary-only",
        "--ignore-filename-regex",
        NOT_MEASURED,
        "--output-path",
        COVERAGE_REPORT,
    ]);
    if measured != ExitCode::SUCCESS {
        return measured;
    }
    let report_text = match fs::read_to_string(COVERAGE_REPORT) {
        Ok(text) => text,
        Err(error) => return failure(&format!("cannot read {COVERAGE_REPORT}: {error}")),
    };
    let measured = match json::parse(&report_text) {
        Ok(value) => value,
        Err(error) => return failure(&format!("{COVERAGE_REPORT}: {}", error.describe())),
    };
    let root = match std::env::current_dir() {
        Ok(root) => root.display().to_string(),
        Err(error) => return failure(&format!("cannot read the current folder: {error}")),
    };
    let tallies = coverage::tallies(&measured, &root);
    for tally in &tallies {
        report(&format!("coverage: {}", tally.describe()));
    }
    let shortfalls = coverage::shortfalls(&tallies);
    for shortfall in &shortfalls {
        report(&shortfall.describe());
    }
    if shortfalls.is_empty() {
        return ExitCode::SUCCESS;
    }
    failure("the coverage is too low; write tests for the code that the tests do not run")
}
