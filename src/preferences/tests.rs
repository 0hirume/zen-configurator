use std::collections::BTreeMap;

use super::{parse, render};
use crate::fixture;

#[test]
fn rendered_preferences_parse_back_identically() {
    let preferences: BTreeMap<String, serde_json::Value> =
        serde_json::from_str(&fixture::read("preferences/rendered.json")).unwrap();

    assert_eq!(parse(&render(&preferences)), preferences);
}
