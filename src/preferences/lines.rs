use std::collections::BTreeMap;
use std::sync::LazyLock;

use regex::Regex;
use serde_json::{Map, Value, json};

use crate::configuration::Toolbar;

pub(crate) const TOOLBAR_PREFERENCE: &str = "browser.uiCustomization.state";

static PREFERENCE_LINE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"^user_pref\("((?:\\.|[^"\\])*)",\s*(.*?)\);$"#).expect("valid preference pattern")
});

pub(crate) fn parse(text: &str) -> BTreeMap<String, Value> {
    let mut preferences = BTreeMap::new();

    for line in text.lines() {
        let Some(captures) = PREFERENCE_LINE.captures(line.trim()) else {
            continue;
        };

        let Ok(name) = serde_json::from_str::<String>(&format!("\"{}\"", &captures[1])) else {
            continue;
        };

        if let Ok(value) = serde_json::from_str::<Value>(&captures[2]) {
            preferences.insert(name, value);
        }
    }

    preferences
}

pub(crate) fn render(preferences: &BTreeMap<String, Value>) -> String {
    preferences
        .iter()
        .map(|(name, value)| format!("user_pref({}, {});\n", json!(name), value))
        .collect::<Vec<_>>()
        .concat()
}

pub(crate) fn toolbar_state(toolbar: &Toolbar) -> Option<String> {
    if toolbar.placements.is_empty() {
        return None;
    }

    let mut placements = Map::new();

    for (area, items) in &toolbar.placements {
        placements.insert(area.clone(), json!(items));
    }

    let mut state = Map::new();
    state.insert("placements".to_string(), Value::Object(placements));

    if let Some(version) = toolbar.current_version {
        state.insert("currentVersion".to_string(), json!(version));
    }

    Some(Value::Object(state).to_string())
}
