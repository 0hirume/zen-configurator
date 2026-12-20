use std::collections::BTreeMap;

use super::base::extract_base;
use crate::configuration::{PreferenceValue, Preset};

fn preset(entries: &[(&str, i64)]) -> Preset {
    Preset {
        preferences: entries
            .iter()
            .map(|(name, value)| ((*name).to_string(), PreferenceValue::Integer(*value)))
            .collect(),
        ..Preset::default()
    }
}

#[test]
fn shared_values_move_to_base_and_differences_stay() {
    let mut profiles = BTreeMap::new();
    profiles.insert("a".to_string(), preset(&[("shared", 1), ("different", 1)]));
    profiles.insert("b".to_string(), preset(&[("shared", 1), ("different", 2)]));

    let base = extract_base(&mut profiles);

    assert_eq!(base.preferences.len(), 1);
    assert!(base.preferences.contains_key("shared"));
    assert_eq!(profiles["a"].preferences.len(), 1);

    assert_eq!(
        profiles["b"].preferences["different"],
        PreferenceValue::Integer(2)
    );
}
