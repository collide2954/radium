#[cfg(test)]
mod tests;

use crate::{json, toml};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    Metadata,
    Unlisted {
        package: String,
        dependency: String,
    },
    Requirement {
        package: String,
        dependency: String,
        found: String,
    },
    NotUsed {
        package: String,
        dependency: String,
    },
    Field {
        dependency: String,
        field: &'static str,
    },
}

impl Problem {
    #[must_use]
    pub fn describe(&self) -> String {
        match self {
            Self::Metadata => "cargo metadata gave an unexpected form".to_owned(),
            Self::Unlisted {
                package,
                dependency,
            } => format!(
                "{package} uses {dependency}, but design/dependencies.toml does not list it for {package}"
            ),
            Self::Requirement {
                package,
                dependency,
                found,
            } => format!(
                "{package} uses {dependency} {found}, but design/dependencies.toml gives a different requirement"
            ),
            Self::NotUsed {
                package,
                dependency,
            } => format!(
                "design/dependencies.toml names {package} as a user of {dependency}, but {package} does not use it"
            ),
            Self::Field { dependency, field } => format!(
                "the entry {dependency} in design/dependencies.toml needs a value for {field}"
            ),
        }
    }
}

const TEXT_FIELDS: [&str; 3] = ["reason", "adr", "requirement"];

struct Use {
    package: String,
    dependency: String,
    requirement: String,
}

#[must_use]
pub fn problems(metadata: &json::Value, allowlist: &[toml::Table]) -> Vec<Problem> {
    let Some(uses) = external_uses(metadata) else {
        return vec![Problem::Metadata];
    };
    let entries: Vec<&toml::Table> = allowlist
        .iter()
        .filter(|table| !table.name.is_empty())
        .collect();
    let mut found: Vec<Problem> = uses
        .iter()
        .filter_map(|used| use_problem(used, &entries))
        .collect();
    for entry in entries {
        found.extend(entry_problems(entry, &uses));
    }
    found
}

fn external_uses(metadata: &json::Value) -> Option<Vec<Use>> {
    let mut uses = Vec::new();
    for package in metadata.get("packages")?.as_array()? {
        let name = package.get("name")?.as_str()?;
        for dependency in package.get("dependencies")?.as_array()? {
            if dependency
                .get("source")
                .and_then(json::Value::as_str)
                .is_none()
            {
                continue;
            }
            uses.push(Use {
                package: name.to_owned(),
                dependency: dependency.get("name")?.as_str()?.to_owned(),
                requirement: dependency.get("req")?.as_str()?.to_owned(),
            });
        }
    }
    Some(uses)
}

fn use_problem(used: &Use, entries: &[&toml::Table]) -> Option<Problem> {
    let entry = entries
        .iter()
        .find(|entry| entry.name == used.dependency)
        .filter(|entry| users(entry).contains(&used.package.as_str()));
    let Some(entry) = entry else {
        return Some(Problem::Unlisted {
            package: used.package.clone(),
            dependency: used.dependency.clone(),
        });
    };
    let requirement = entry.get("requirement").and_then(toml::Item::as_text);
    (requirement.is_some() && requirement != Some(used.requirement.as_str())).then(|| {
        Problem::Requirement {
            package: used.package.clone(),
            dependency: used.dependency.clone(),
            found: used.requirement.clone(),
        }
    })
}

fn users(entry: &toml::Table) -> Vec<&str> {
    entry
        .get("used_by")
        .and_then(toml::Item::as_list)
        .unwrap_or_default()
        .iter()
        .map(String::as_str)
        .collect()
}

fn entry_problems(entry: &toml::Table, uses: &[Use]) -> Vec<Problem> {
    let field = |field| Problem::Field {
        dependency: entry.name.clone(),
        field,
    };
    let mut found: Vec<Problem> = TEXT_FIELDS
        .into_iter()
        .filter(|name| {
            entry
                .get(name)
                .and_then(toml::Item::as_text)
                .is_none_or(str::is_empty)
        })
        .map(field)
        .collect();
    if entry.get("used_by").and_then(toml::Item::as_list).is_none() {
        found.push(field("used_by"));
    }
    for user in users(entry) {
        let is_used = uses
            .iter()
            .any(|each| each.package == user && each.dependency == entry.name);
        if !is_used {
            found.push(Problem::NotUsed {
                package: user.to_owned(),
                dependency: entry.name.clone(),
            });
        }
    }
    found
}
