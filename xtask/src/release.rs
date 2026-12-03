use std::fmt;

#[cfg(test)]
mod tests;

const PACKAGE_TABLE: &str = "[workspace.package]";
const UNRELEASED: &str = "## [Unreleased]\n";
const NEXT_SECTION: &str = "\n## [";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    Major,
    Minor,
    Patch,
}

#[must_use]
pub fn part_named(name: &str) -> Option<Part> {
    match name {
        "major" => Some(Part::Major),
        "minor" => Some(Part::Minor),
        "patch" => Some(Part::Patch),
        _ => None,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
}

impl Version {
    #[must_use]
    pub fn parse(text: &str) -> Option<Version> {
        let mut numbers = text.split('.').map(|part| part.parse::<u64>().ok());
        let version = Version {
            major: numbers.next()??,
            minor: numbers.next()??,
            patch: numbers.next()??,
        };
        numbers.next().is_none().then_some(version)
    }

    #[must_use]
    pub fn bumped(self, part: Part) -> Version {
        match part {
            Part::Major => Version {
                major: self.major + 1,
                minor: 0,
                patch: 0,
            },
            Part::Minor => Version {
                minor: self.minor + 1,
                patch: 0,
                ..self
            },
            Part::Patch => Version {
                patch: self.patch + 1,
                ..self
            },
        }
    }
}

impl fmt::Display for Version {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

fn version_value(line: &str) -> Option<&str> {
    let rest = line.trim().strip_prefix("version")?.trim_start();
    let quoted = rest.strip_prefix('=')?.trim();
    quoted.strip_prefix('"')?.strip_suffix('"')
}

fn version_line(manifest: &str) -> Result<(usize, Version), String> {
    let mut in_package = false;
    for (index, line) in manifest.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            in_package = trimmed == PACKAGE_TABLE;
        } else if let Some(value) = version_value(line).filter(|_| in_package) {
            let version =
                Version::parse(value).ok_or_else(|| format!("the version {value} is not valid"))?;
            return Ok((index, version));
        }
    }
    Err(format!("{PACKAGE_TABLE} has no version"))
}

pub fn workspace_version(manifest: &str) -> Result<Version, String> {
    version_line(manifest).map(|(_, version)| version)
}

pub fn with_workspace_version(manifest: &str, version: Version) -> Result<String, String> {
    let (found, _) = version_line(manifest)?;
    let mut out = String::with_capacity(manifest.len());
    for (index, line) in manifest.split_inclusive('\n').enumerate() {
        if index == found {
            out.push_str("version = \"");
            out.push_str(&version.to_string());
            out.push_str("\"\n");
        } else {
            out.push_str(line);
        }
    }
    Ok(out)
}

pub fn released_changelog(changelog: &str, version: Version, date: &str) -> Result<String, String> {
    let start = changelog
        .find(UNRELEASED)
        .ok_or_else(|| "the changelog has no Unreleased section".to_owned())?;
    let body_start = start + UNRELEASED.len();
    let body = &changelog[body_start..];
    let body_end = body.find(NEXT_SECTION).unwrap_or(body.len());
    if !body[..body_end].lines().any(|line| line.starts_with("- ")) {
        return Err("the Unreleased section has no changes".to_owned());
    }
    Ok(format!(
        "{}\n## [{version}] - {date}\n{body}",
        &changelog[..body_start]
    ))
}

#[must_use]
pub fn civil_date(days: u64) -> String {
    let shifted = days + 719_468;
    let era = shifted / 146_097;
    let day_of_era = shifted - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    };
    let year = year_of_era + era * 400 + u64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}
