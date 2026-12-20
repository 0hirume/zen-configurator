use std::path::Path;

use anyhow::Result;

use crate::addons::{self, Client};
use crate::configuration::{AddonSpecification, DetailedAddon, PreferenceValue, Preset};
use crate::preferences;
use crate::session;

fn read_addons(profile: &Path, client: &Client) -> Result<Vec<AddonSpecification>> {
    let mut specifications = Vec::new();

    for addon in addons::installed(profile)? {
        if addon.location != "app-profile" || !addon.active || addon.user_disabled {
            continue;
        }

        let slug = addon
            .source_url
            .as_deref()
            .and_then(addons::slug_from_source)
            .or_else(|| client.slug_for(&addon.id));

        match (slug, addon.source_uri) {
            (Some(slug), _) => specifications.push(AddonSpecification::Slug(slug)),

            (None, Some(url)) => specifications.push(AddonSpecification::Detailed(DetailedAddon {
                id: addon.id,
                url,
                sha256: None,
            })),

            (None, None) => eprintln!("skipping {}: no install source recorded", addon.id),
        }
    }

    specifications.sort_by(|left, right| left.key().cmp(right.key()));

    Ok(specifications)
}

pub(super) fn read_profile(path: &Path, client: &Client) -> Result<Preset> {
    let imported = preferences::read_profile(path)?;

    Ok(Preset {
        preferences: imported
            .preferences
            .iter()
            .filter_map(|(name, value)| Some((name.clone(), PreferenceValue::from_json(value)?)))
            .collect(),
        addons: read_addons(path, client)?,
        toolbar: imported.toolbar,
        theme: session::read(path)?.and_then(|session| session::read_theme(&session)),
        ..Preset::default()
    })
}
