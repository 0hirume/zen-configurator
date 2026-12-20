use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub(crate) enum PreferenceValue {
    Boolean(bool),
    Integer(i64),
    Float(f64),
    Text(String),
}

impl PreferenceValue {
    pub(crate) fn to_json(&self) -> Value {
        serde_json::to_value(self).unwrap_or(Value::Null)
    }

    pub(crate) fn from_json(value: &Value) -> Option<Self> {
        match value {
            Value::Bool(boolean) => Some(Self::Boolean(*boolean)),

            Value::Number(number) => number
                .as_i64()
                .map(Self::Integer)
                .or_else(|| number.as_f64().map(Self::Float)),

            Value::String(text) => Some(Self::Text(text.clone())),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct DetailedAddon {
    pub(crate) id: String,
    pub(crate) url: String,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) sha256: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub(crate) enum AddonSpecification {
    Slug(String),
    Detailed(DetailedAddon),
}

impl AddonSpecification {
    pub(crate) fn key(&self) -> &str {
        match self {
            Self::Slug(slug) => slug,
            Self::Detailed(detailed) => &detailed.id,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct Toolbar {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) current_version: Option<u32>,

    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) placements: BTreeMap<String, Vec<String>>,
}

impl Toolbar {
    pub(crate) fn is_empty(&self) -> bool {
        self.current_version.is_none() && self.placements.is_empty()
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct Theme {
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub(crate) kind: Option<String>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) opacity: Option<f64>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) texture: Option<f64>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) colors: Option<Vec<String>>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) gradient_colors: Option<Vec<Value>>,

    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) all_spaces: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct Preset {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) extends: Option<String>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) zen_profile: Option<String>,

    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) preferences: BTreeMap<String, PreferenceValue>,

    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) addons: Vec<AddonSpecification>,

    #[serde(default, skip_serializing_if = "Toolbar::is_empty")]
    pub(crate) toolbar: Toolbar,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) theme: Option<Theme>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct Configuration {
    #[serde(default)]
    pub(crate) base: Preset,

    #[serde(default)]
    pub(crate) profiles: BTreeMap<String, Preset>,
}
