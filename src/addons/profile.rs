use std::fs;
use std::path::Path;

use anyhow::{Context as _, Result};
use serde_json::Value;

#[derive(Debug, Clone)]
pub(crate) struct InstalledAddon {
    pub(crate) id: String,
    pub(crate) location: String,
    pub(crate) active: bool,
    pub(crate) user_disabled: bool,
    pub(crate) source_url: Option<String>,
    pub(crate) source_uri: Option<String>,
}

pub(crate) fn installed(profile: &Path) -> Result<Vec<InstalledAddon>> {
    let file = profile.join("extensions.json");

    if !file.is_file() {
        return Ok(Vec::new());
    }

    let text =
        fs::read_to_string(&file).with_context(|| format!("cannot read {}", file.display()))?;

    let document: Value = serde_json::from_str(&text)
        .with_context(|| format!("{} is not valid JSON", file.display()))?;

    let addons = document
        .get("addons")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();

    Ok(addons
        .iter()
        .filter(|addon| addon.get("type").and_then(Value::as_str) == Some("extension"))
        .filter_map(|addon| {
            Some(InstalledAddon {
                id: addon.get("id")?.as_str()?.to_string(),
                location: addon.get("location")?.as_str()?.to_string(),
                active: addon
                    .get("active")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
                user_disabled: addon
                    .get("userDisabled")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
                source_url: addon
                    .pointer("/installTelemetryInfo/sourceURL")
                    .and_then(Value::as_str)
                    .map(str::to_string),
                source_uri: addon
                    .get("sourceURI")
                    .and_then(Value::as_str)
                    .map(str::to_string),
            })
        })
        .collect())
}

pub(crate) fn is_present(profile: &Path, id: &str) -> Result<bool> {
    let file = profile.join("extensions").join(format!("{id}.xpi"));

    if file.exists() || profile.join("extensions").join(id).exists() {
        return Ok(true);
    }

    Ok(installed(profile)?
        .iter()
        .any(|addon| addon.id == id && addon.location == "app-profile"))
}

pub(crate) fn slug_from_source(source_url: &str) -> Option<String> {
    let path = source_url.split(['?', '#']).next()?;
    let mut segments = path.split('/').filter(|segment| !segment.is_empty());

    segments.find(|segment| *segment == "addon")?;

    segments.next().map(str::to_string)
}
