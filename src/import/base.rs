use std::collections::BTreeMap;

use crate::configuration::Preset;

pub(super) fn extract_base(profiles: &mut BTreeMap<String, Preset>) -> Preset {
    let mut base = Preset::default();

    if profiles.len() < 2 {
        return base;
    }

    let first = profiles.values().next().cloned().unwrap_or_default();

    for (name, value) in &first.preferences {
        if profiles
            .values()
            .all(|preset| preset.preferences.get(name) == Some(value))
        {
            base.preferences.insert(name.clone(), value.clone());
        }
    }

    for addon in &first.addons {
        if profiles
            .values()
            .all(|preset| preset.addons.contains(addon))
        {
            base.addons.push(addon.clone());
        }
    }

    if profiles
        .values()
        .all(|preset| preset.toolbar.current_version == first.toolbar.current_version)
    {
        base.toolbar.current_version = first.toolbar.current_version;
    }

    for (area, items) in &first.toolbar.placements {
        if profiles
            .values()
            .all(|preset| preset.toolbar.placements.get(area) == Some(items))
        {
            base.toolbar.placements.insert(area.clone(), items.clone());
        }
    }

    for preset in profiles.values_mut() {
        preset
            .preferences
            .retain(|name, _| !base.preferences.contains_key(name));

        preset.addons.retain(|addon| !base.addons.contains(addon));

        if preset.toolbar.current_version == base.toolbar.current_version {
            preset.toolbar.current_version = None;
        }

        preset
            .toolbar
            .placements
            .retain(|area, _| !base.toolbar.placements.contains_key(area));
    }

    base
}
