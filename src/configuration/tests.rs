use super::{Configuration, PreferenceValue};
use crate::fixture;

fn parse(name: &str) -> Configuration {
    let configuration: Configuration = toml::from_str(&fixture::read(name)).unwrap();
    configuration.validate().unwrap();

    configuration
}

#[test]
fn profiles_inherit_base_then_parent_then_themselves() {
    let configuration = parse("configuration/inheritance.toml");

    let resolved = configuration.resolve("child").unwrap();

    assert_eq!(resolved.preferences["a"], PreferenceValue::Integer(1));
    assert_eq!(resolved.preferences["b"], PreferenceValue::Integer(2));
    assert_eq!(resolved.preferences["c"], PreferenceValue::Integer(3));
}

#[test]
fn addons_merge_by_key_and_toolbar_areas_merge_individually() {
    let configuration = parse("configuration/merging.toml");

    let resolved = configuration.resolve("MAIN").unwrap();

    assert_eq!(resolved.addons.len(), 3);
    assert_eq!(resolved.toolbar.current_version, Some(28));

    assert_eq!(
        resolved.toolbar.placements["nav-bar"],
        vec!["b".to_string()]
    );

    assert_eq!(
        resolved.toolbar.placements["TabsToolbar"],
        vec!["tabs".to_string()]
    );
}

#[test]
fn circular_extends_is_rejected() {
    let configuration = parse("configuration/circular.toml");

    configuration.resolve("a").unwrap_err();
}
