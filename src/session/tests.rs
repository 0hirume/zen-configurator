use serde_json::json;

use super::container::{decode, encode};
use super::plan_theme;
use crate::configuration::Theme;
use crate::fixture;

#[test]
fn container_round_trips_unicode_and_large_payloads() {
    let mut session: serde_json::Value =
        serde_json::from_str(&fixture::read("session/unicode.json")).unwrap();

    session["padding"] = json!("x".repeat(50_000));

    assert_eq!(decode(&encode(&session).unwrap()).unwrap(), session);
}

#[test]
fn theme_is_applied_to_the_first_workspace_only_and_second_run_is_a_no_op() {
    let session: serde_json::Value =
        serde_json::from_str(&fixture::read("session/theme.json")).unwrap();

    let theme = Theme {
        opacity: Some(0.9),
        texture: Some(0.0),
        colors: Some(vec!["#000000".into(), "#ffffff".into()]),
        ..Theme::default()
    };

    let change = plan_theme(&session, &theme).unwrap().unwrap();

    assert_eq!(change.session["spaces"][0]["theme"]["opacity"], json!(0.9));

    assert_eq!(
        change.session["spaces"][0]["theme"]["gradientColors"][0]["algorithm"],
        json!("floating")
    );

    assert_eq!(
        change.session["spaces"][0]["theme"]["gradientColors"][1]["c"],
        json!([255, 255, 255])
    );

    assert_eq!(change.session["spaces"][1]["theme"]["opacity"], json!(0.1));

    assert!(plan_theme(&change.session, &theme).unwrap().is_none());
}
