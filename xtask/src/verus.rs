#[cfg(test)]
mod tests;

use crate::json;

#[must_use]
pub fn verified_packages(metadata: &json::Value) -> Vec<String> {
    metadata
        .get("packages")
        .and_then(json::Value::as_array)
        .unwrap_or_default()
        .iter()
        .filter(|package| {
            package
                .get("metadata")
                .and_then(|metadata| metadata.get("verus"))
                .and_then(|verus| verus.get("verify"))
                .and_then(json::Value::as_bool)
                == Some(true)
        })
        .filter_map(|package| package.get("name")?.as_str().map(str::to_owned))
        .collect()
}
