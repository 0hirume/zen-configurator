use anyhow::{Context as _, Result};
use serde_json::{Value, json};

use crate::configuration::Theme;

pub(crate) fn parse_color(color: &str) -> Result<[u8; 3]> {
    let digits = color
        .strip_prefix('#')
        .filter(|digits| digits.len() == 6 && digits.chars().all(|digit| digit.is_ascii_hexdigit()))
        .with_context(|| format!("expected a six-digit hexadecimal color, got {color}"))?;

    let channel = |index: usize| u8::from_str_radix(&digits[index..index + 2], 16);

    Ok([channel(0)?, channel(2)?, channel(4)?])
}

pub(crate) fn hexadecimal_color(value: &Value) -> Option<String> {
    let channels = value.get("c")?.as_array()?;

    if channels.len() != 3 {
        return None;
    }

    let digits: Option<Vec<String>> = channels
        .iter()
        .map(|channel| channel.as_u64().map(|value| format!("{value:02x}")))
        .collect();

    Some(format!("#{}", digits?.concat()))
}

pub(crate) fn equivalent(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::Number(left), Value::Number(right)) => left.as_f64() == right.as_f64(),

        (Value::Array(left), Value::Array(right)) => {
            left.len() == right.len() && left.iter().zip(right).all(|(a, b)| equivalent(a, b))
        }

        (Value::Object(left), Value::Object(right)) => {
            left.len() == right.len()
                && left.iter().all(|(key, value)| {
                    right.get(key).is_some_and(|other| equivalent(value, other))
                })
        }

        _ => left == right,
    }
}

fn desired_theme(current: &Value, theme: &Theme) -> Result<Value> {
    let mut desired = current.as_object().cloned().unwrap_or_default();

    if let Some(kind) = &theme.kind {
        desired.insert("type".into(), json!(kind));
    }

    if let Some(opacity) = theme.opacity {
        desired.insert("opacity".into(), json!(opacity));
    }

    if let Some(texture) = theme.texture {
        desired.insert("texture".into(), json!(texture));
    }

    if theme.colors.is_some() || theme.gradient_colors.is_some() {
        let mut gradient: Vec<Value> = theme
            .gradient_colors
            .clone()
            .or_else(|| {
                current
                    .get("gradientColors")
                    .and_then(Value::as_array)
                    .cloned()
            })
            .unwrap_or_default();

        if let Some(colors) = &theme.colors {
            for (index, color) in colors.iter().enumerate() {
                let channels = parse_color(color)?;

                match gradient.get_mut(index) {
                    Some(Value::Object(entry)) => {
                        entry.insert("c".into(), json!(channels));
                    }

                    _ => gradient.push(json!({ "c": channels })),
                }
            }

            gradient.truncate(colors.len());
        }

        desired.insert("gradientColors".into(), Value::Array(gradient));
    }

    Ok(Value::Object(desired))
}

fn summarize(key: &str, value: Option<&Value>) -> String {
    match (key, value) {
        (_, None) => "unset".to_string(),

        ("gradientColors", Some(Value::Array(entries))) => {
            let colors: Vec<String> = entries.iter().filter_map(hexadecimal_color).collect();

            if colors.is_empty() {
                "none".to_string()
            } else {
                colors.join(" ")
            }
        }

        (_, Some(other)) => other.to_string(),
    }
}

pub(crate) struct ThemeChange {
    pub(crate) session: Value,
    pub(crate) details: Vec<String>,
}

pub(crate) fn plan_theme(session: &Value, theme: &Theme) -> Result<Option<ThemeChange>> {
    let mut updated = session.clone();

    let spaces = updated
        .get_mut("spaces")
        .and_then(Value::as_array_mut)
        .filter(|spaces| !spaces.is_empty())
        .context("the session has no workspaces")?;

    let count = if theme.all_spaces { spaces.len() } else { 1 };

    let mut details = Vec::new();

    for (index, space) in spaces.iter_mut().take(count).enumerate() {
        let current = space.get("theme").cloned().unwrap_or_else(|| json!({}));
        let desired = desired_theme(&current, theme)?;

        let Some(desired_object) = desired.as_object() else {
            continue;
        };

        for (key, value) in desired_object {
            if !current
                .get(key)
                .is_some_and(|existing| equivalent(existing, value))
            {
                details.push(format!(
                    "workspace {}: {key} {} -> {}",
                    index + 1,
                    summarize(key, current.get(key)),
                    summarize(key, Some(value))
                ));
            }
        }

        space["theme"] = desired;
    }

    if details.is_empty() {
        Ok(None)
    } else {
        Ok(Some(ThemeChange {
            session: updated,
            details,
        }))
    }
}

pub(crate) fn read_theme(session: &Value) -> Option<Theme> {
    let theme = session.get("spaces")?.as_array()?.first()?.get("theme")?;

    let gradient = theme
        .get("gradientColors")
        .and_then(Value::as_array)
        .cloned();

    let colors: Option<Vec<String>> = gradient
        .as_ref()
        .map(|entries| entries.iter().filter_map(hexadecimal_color).collect());

    Some(Theme {
        kind: theme
            .get("type")
            .and_then(Value::as_str)
            .map(str::to_string),
        opacity: theme.get("opacity").and_then(Value::as_f64),
        texture: theme.get("texture").and_then(Value::as_f64),
        colors,
        gradient_colors: gradient,
        all_spaces: false,
    })
}
