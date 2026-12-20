use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::{Context as _, Result};
use serde_json::Value;

use super::lines::{TOOLBAR_PREFERENCE, parse};
use super::volatile::is_volatile;
use crate::configuration::Toolbar;

pub(crate) struct Imported {
    pub(crate) preferences: BTreeMap<String, Value>,
    pub(crate) toolbar: Toolbar,
}

pub(crate) fn read_profile(profile: &Path) -> Result<Imported> {
    let file = profile.join("prefs.js");

    let text =
        fs::read_to_string(&file).with_context(|| format!("cannot read {}", file.display()))?;

    let all = parse(&text);
    let mut toolbar = Toolbar::default();

    if let Some(Value::String(state)) = all.get(TOOLBAR_PREFERENCE)
        && let Ok(state) = serde_json::from_str::<Value>(state)
    {
        toolbar.current_version = state
            .get("currentVersion")
            .and_then(Value::as_u64)
            .and_then(|version| u32::try_from(version).ok());

        if let Some(Value::Object(placements)) = state.get("placements") {
            for (area, items) in placements {
                if let Some(items) = items.as_array() {
                    toolbar.placements.insert(
                        area.clone(),
                        items
                            .iter()
                            .filter_map(|item| item.as_str().map(str::to_string))
                            .collect(),
                    );
                }
            }
        }
    }

    let preferences = all
        .into_iter()
        .filter(|(name, _)| !is_volatile(name))
        .collect();

    Ok(Imported {
        preferences,
        toolbar,
    })
}
