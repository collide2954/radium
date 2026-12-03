#[cfg(test)]
mod tests;

use crate::json;

pub const MINIMUM_LINES: u64 = 95;
pub const MINIMUM_REGIONS: u64 = 90;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tally {
    pub name: String,
    pub lines: (u64, u64),
    pub regions: (u64, u64),
}

impl Tally {
    #[must_use]
    pub fn describe(&self) -> String {
        format!(
            "{}: lines {}, regions {}",
            self.name,
            percent(tenths(self.lines)),
            percent(tenths(self.regions))
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shortfall {
    pub name: String,
    pub kind: &'static str,
    pub tenths: u64,
    pub minimum: u64,
}

impl Shortfall {
    #[must_use]
    pub fn describe(&self) -> String {
        format!(
            "{}: {} of the {} are covered; the minimum is {}%",
            self.name,
            percent(self.tenths),
            self.kind,
            self.minimum
        )
    }
}

fn tenths((count, covered): (u64, u64)) -> u64 {
    (covered * 1000).checked_div(count).unwrap_or(1000)
}

fn percent(tenths: u64) -> String {
    format!("{}.{}%", tenths / 10, tenths % 10)
}

#[must_use]
pub fn crate_of(path: &str, root: &str) -> Option<String> {
    let path = path.replace('\\', "/");
    let root = root.replace('\\', "/");
    let relative = path
        .strip_prefix(root.trim_end_matches('/'))?
        .strip_prefix('/')?;
    let mut parts = relative.split('/');
    match parts.next()? {
        "crates" => parts.next().map(str::to_owned),
        "xtask" => Some("xtask".to_owned()),
        _ => None,
    }
}

#[must_use]
pub fn tallies(report: &json::Value, root: &str) -> Vec<Tally> {
    let mut found: Vec<Tally> = Vec::new();
    let files = report
        .get("data")
        .and_then(json::Value::as_array)
        .unwrap_or_default()
        .iter()
        .filter_map(|data| data.get("files")?.as_array())
        .flatten();
    for file in files {
        let Some(name) = file
            .get("filename")
            .and_then(json::Value::as_str)
            .and_then(|path| crate_of(path, root))
        else {
            continue;
        };
        let lines = pair(file, "lines");
        let regions = pair(file, "regions");
        if let Some(tally) = found.iter_mut().find(|tally| tally.name == name) {
            tally.lines = (tally.lines.0 + lines.0, tally.lines.1 + lines.1);
            tally.regions = (tally.regions.0 + regions.0, tally.regions.1 + regions.1);
        } else {
            found.push(Tally {
                name,
                lines,
                regions,
            });
        }
    }
    found.sort_by(|left, right| left.name.cmp(&right.name));
    found
}

fn pair(file: &json::Value, kind: &str) -> (u64, u64) {
    let number = |field| {
        file.get("summary")
            .and_then(|summary| summary.get(kind))
            .and_then(|counts| counts.get(field))
            .and_then(|value| match value {
                json::Value::Number(text) => text.parse().ok(),
                _ => None,
            })
            .unwrap_or(0)
    };
    (number("count"), number("covered"))
}

#[must_use]
pub fn shortfalls(tallies: &[Tally]) -> Vec<Shortfall> {
    let mut found = Vec::new();
    for tally in tallies.iter().filter(|tally| !tally.name.ends_with("-sys")) {
        for (kind, counts, minimum) in [
            ("lines", tally.lines, MINIMUM_LINES),
            ("regions", tally.regions, MINIMUM_REGIONS),
        ] {
            if counts.1 * 100 < counts.0 * minimum {
                found.push(Shortfall {
                    name: tally.name.clone(),
                    kind,
                    tenths: tenths(counts),
                    minimum,
                });
            }
        }
    }
    found
}
