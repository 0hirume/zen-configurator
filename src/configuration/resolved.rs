use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use anyhow::{Context as _, Result, bail};

use super::model::{AddonSpecification, Configuration, PreferenceValue, Preset, Theme, Toolbar};

#[derive(Debug, Clone, Default)]
pub(crate) struct ResolvedProfile {
    pub(crate) preferences: BTreeMap<String, PreferenceValue>,
    pub(crate) addons: Vec<AddonSpecification>,
    pub(crate) toolbar: Toolbar,
    pub(crate) theme: Option<Theme>,
}

impl ResolvedProfile {
    fn merge(&mut self, preset: &Preset) {
        for (name, value) in &preset.preferences {
            self.preferences.insert(name.clone(), value.clone());
        }

        for addon in &preset.addons {
            match self
                .addons
                .iter_mut()
                .find(|existing| existing.key() == addon.key())
            {
                Some(existing) => *existing = addon.clone(),
                None => self.addons.push(addon.clone()),
            }
        }

        if preset.toolbar.current_version.is_some() {
            self.toolbar.current_version = preset.toolbar.current_version;
        }

        for (area, items) in &preset.toolbar.placements {
            self.toolbar.placements.insert(area.clone(), items.clone());
        }

        if let Some(theme) = &preset.theme {
            self.theme = Some(theme.clone());
        }
    }
}

impl Configuration {
    pub(crate) fn load(path: &Path) -> Result<Self> {
        let text =
            fs::read_to_string(path).with_context(|| format!("cannot read {}", path.display()))?;

        let configuration: Self = toml::from_str(&text)
            .with_context(|| format!("invalid configuration in {}", path.display()))?;

        configuration.validate()?;

        Ok(configuration)
    }

    pub(crate) fn validate(&self) -> Result<()> {
        if self.base.extends.is_some() || self.base.zen_profile.is_some() {
            bail!("[base] cannot set extends or zen_profile");
        }

        for (name, preset) in &self.profiles {
            if let Some(parent) = &preset.extends
                && !parent.eq_ignore_ascii_case("base")
                && self.lookup(parent).is_none()
            {
                bail!("profile {name} extends unknown profile {parent}");
            }
        }

        Ok(())
    }

    pub(crate) fn lookup(&self, query: &str) -> Option<(&String, &Preset)> {
        self.profiles
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(query))
    }

    pub(crate) fn select(&self, queries: &[String]) -> Result<Vec<String>> {
        if queries.is_empty() {
            return Ok(self.profiles.keys().cloned().collect());
        }

        queries
            .iter()
            .map(|query| {
                self.lookup(query)
                    .map(|(name, _)| name.clone())
                    .with_context(|| {
                        format!(
                            "unknown profile {query}; configured profiles: {}",
                            self.profiles.keys().cloned().collect::<Vec<_>>().join(", ")
                        )
                    })
            })
            .collect()
    }

    pub(crate) fn resolve(&self, name: &str) -> Result<ResolvedProfile> {
        let mut chain: Vec<&Preset> = Vec::new();
        let mut visited = BTreeSet::new();
        let mut current = name.to_string();

        loop {
            let (key, preset) = self
                .lookup(&current)
                .with_context(|| format!("unknown profile {current}"))?;

            if !visited.insert(key.to_lowercase()) {
                bail!("profile {name} has a circular extends chain");
            }

            chain.push(preset);

            match preset.extends.as_deref() {
                Some(parent) if !parent.eq_ignore_ascii_case("base") => {
                    current = parent.to_string();
                }

                _ => break,
            }
        }

        let mut resolved = ResolvedProfile::default();
        resolved.merge(&self.base);

        for preset in chain.into_iter().rev() {
            resolved.merge(preset);
        }

        Ok(resolved)
    }
}
