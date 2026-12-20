use std::collections::BTreeMap;
use std::fs;

use anyhow::{Context as _, Result};
use serde_json::{Value, json};

use crate::addons::{self, Client, ResolvedAddon};
use crate::atomic;
use crate::configuration::ResolvedProfile;
use crate::directory::{self, Profile};
use crate::preferences::{self, TOOLBAR_PREFERENCE};
use crate::session::{self, ThemeChange};
use crate::terminal;

const AUTO_DISABLE_SCOPES: &str = "extensions.autoDisableScopes";
const PROFILE_SCOPE_ENABLED: i64 = 14;

pub(crate) enum PreferenceChange {
    Added {
        name: String,
        value: Value,
    },

    Changed {
        name: String,
        old: Value,
        new: Value,
    },

    Removed {
        name: String,
        old: Value,
    },
}

pub(crate) struct AddonAction {
    pub(crate) addon: ResolvedAddon,
    pub(crate) present: bool,
}

pub(crate) enum ThemeAction {
    None,
    MissingSession,
    Unchanged,
    Change(ThemeChange),
}

pub(crate) struct Plan {
    pub(crate) name: String,
    pub(crate) profile: Profile,
    user_js: String,
    pub(crate) preferences: Vec<PreferenceChange>,
    pub(crate) addons: Vec<AddonAction>,
    pub(crate) theme: ThemeAction,
}

fn show(name: &str, value: &Value) -> String {
    if name == TOOLBAR_PREFERENCE {
        return "toolbar layout".to_string();
    }

    let text = value.to_string();

    if text.chars().count() > 70 {
        format!("{}…", text.chars().take(69).collect::<String>())
    } else {
        text
    }
}

impl Plan {
    pub(crate) fn build(
        name: &str,
        resolved: &ResolvedProfile,
        profile: &Profile,
        client: &Client,
    ) -> Result<Self> {
        let mut desired: BTreeMap<String, Value> = resolved
            .preferences
            .iter()
            .map(|(name, value)| (name.clone(), value.to_json()))
            .collect();

        if let Some(state) = preferences::toolbar_state(&resolved.toolbar) {
            desired.insert(TOOLBAR_PREFERENCE.to_string(), Value::String(state));
        }

        if !resolved.addons.is_empty() {
            desired
                .entry(AUTO_DISABLE_SCOPES.to_string())
                .or_insert(json!(PROFILE_SCOPE_ENABLED));
        }

        let path = profile.path.join("user.js");

        let existing = if path.is_file() {
            preferences::parse(
                &fs::read_to_string(&path)
                    .with_context(|| format!("cannot read {}", path.display()))?,
            )
        } else {
            BTreeMap::new()
        };

        let mut changes = Vec::new();

        for (name, value) in &desired {
            match existing.get(name) {
                None => changes.push(PreferenceChange::Added {
                    name: name.clone(),
                    value: value.clone(),
                }),

                Some(old) if !session::equivalent(old, value) => {
                    changes.push(PreferenceChange::Changed {
                        name: name.clone(),
                        old: old.clone(),
                        new: value.clone(),
                    });
                }

                Some(_) => {}
            }
        }

        for (name, old) in &existing {
            if !desired.contains_key(name) {
                changes.push(PreferenceChange::Removed {
                    name: name.clone(),
                    old: old.clone(),
                });
            }
        }

        let mut addon_actions = Vec::new();

        for specification in &resolved.addons {
            let addon = client.resolve(specification)?;
            let present = addons::is_present(&profile.path, &addon.id)?;

            addon_actions.push(AddonAction { addon, present });
        }

        let theme = match &resolved.theme {
            None => ThemeAction::None,

            Some(theme) => match session::read(&profile.path)? {
                None => ThemeAction::MissingSession,

                Some(current) => match session::plan_theme(&current, theme)? {
                    Some(change) => ThemeAction::Change(change),
                    None => ThemeAction::Unchanged,
                },
            },
        };

        Ok(Self {
            name: name.to_string(),
            profile: profile.clone(),
            user_js: preferences::render(&desired),
            preferences: changes,
            addons: addon_actions,
            theme,
        })
    }

    pub(crate) fn changed(&self) -> bool {
        !self.preferences.is_empty()
            || self.addons.iter().any(|action| !action.present)
            || matches!(self.theme, ThemeAction::Change(_))
    }

    pub(crate) fn print(&self) {
        println!(
            "{} {} {}",
            terminal::bold(&self.name),
            terminal::dim("->"),
            terminal::bold(&self.profile.name)
        );

        println!(
            "  {}",
            terminal::dim(&self.profile.path.display().to_string())
        );

        if !directory::has_launched(&self.profile.path) {
            println!(
                "  {}",
                terminal::yellow("this profile has never been launched")
            );
        }

        self.print_preferences();
        self.print_addons();
        self.print_theme();
    }

    fn print_preferences(&self) {
        if self.preferences.is_empty() {
            println!("  preferences  up to date");

            return;
        }

        let count = |kind: fn(&PreferenceChange) -> bool| {
            self.preferences
                .iter()
                .filter(|change| kind(change))
                .count()
        };

        println!(
            "  preferences  {} added, {} changed, {} removed",
            count(|change| matches!(change, PreferenceChange::Added { .. })),
            count(|change| matches!(change, PreferenceChange::Changed { .. })),
            count(|change| matches!(change, PreferenceChange::Removed { .. })),
        );

        for change in &self.preferences {
            match change {
                PreferenceChange::Added { name, value } => {
                    println!(
                        "    {} {name} = {}",
                        terminal::green("+"),
                        show(name, value)
                    );
                }

                PreferenceChange::Changed { name, old, new } => println!(
                    "    {} {name}: {} -> {}",
                    terminal::yellow("~"),
                    show(name, old),
                    show(name, new)
                ),

                PreferenceChange::Removed { name, old } => {
                    println!("    {} {name} = {}", terminal::red("-"), show(name, old));
                }
            }
        }
    }

    fn print_addons(&self) {
        if self.addons.is_empty() {
            return;
        }

        let missing: Vec<&AddonAction> = self
            .addons
            .iter()
            .filter(|action| !action.present)
            .collect();

        if missing.is_empty() {
            println!("  addons       {} installed", self.addons.len());

            return;
        }

        println!(
            "  addons       {} to install, {} installed",
            missing.len(),
            self.addons.len() - missing.len()
        );

        for action in missing {
            println!(
                "    {} {} {}",
                terminal::green("+"),
                action.addon.label,
                terminal::dim(&action.addon.id)
            );
        }
    }

    fn print_theme(&self) {
        match &self.theme {
            ThemeAction::None => {}
            ThemeAction::Unchanged => println!("  theme        up to date"),

            ThemeAction::MissingSession => println!(
                "  theme        {}",
                terminal::yellow("skipped, launch the profile once so Zen creates its session")
            ),

            ThemeAction::Change(change) => {
                println!("  theme        will change");

                for detail in &change.details {
                    println!("    {} {detail}", terminal::yellow("~"));
                }
            }
        }
    }

    pub(crate) fn execute(&self, client: &Client) -> Result<()> {
        if !self.preferences.is_empty() {
            atomic::write(&self.profile.path.join("user.js"), self.user_js.as_bytes())?;
            println!("  wrote user.js");
        }

        for action in self.addons.iter().filter(|action| !action.present) {
            let bytes = client.download(&action.addon.url)?;
            addons::install(&self.profile.path, &action.addon, &bytes)?;
            println!("  installed {}", action.addon.label);
        }

        if let ThemeAction::Change(change) = &self.theme {
            session::write(&self.profile.path, &change.session)?;
            println!("  wrote theme");
        }

        Ok(())
    }
}
