use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::{Result, bail};

use super::base::extract_base;
use super::source::read_profile;
use crate::addons::Client;
use crate::configuration::{Configuration, Preset};
use crate::directory;

pub(crate) fn run(directory: &Path, output: &Path, force: bool, client: &Client) -> Result<()> {
    if output.exists() && !force {
        bail!(
            "{} already exists; pass --force to overwrite it",
            output.display()
        );
    }

    let mut profiles: BTreeMap<String, Preset> = BTreeMap::new();

    for profile in directory::profiles(directory)? {
        if !directory::has_launched(&profile.path) {
            eprintln!("skipping {}: it has never been launched", profile.name);
            continue;
        }

        profiles.insert(profile.name.clone(), read_profile(&profile.path, client)?);
    }

    if profiles.is_empty() {
        bail!("no launched Zen profiles found in {}", directory.display());
    }

    let base = extract_base(&mut profiles);

    let configuration = Configuration { base, profiles };

    fs::write(output, toml::to_string_pretty(&configuration)?)?;

    println!(
        "wrote {} with {} profile(s): {}",
        output.display(),
        configuration.profiles.len(),
        configuration
            .profiles
            .keys()
            .cloned()
            .collect::<Vec<_>>()
            .join(", ")
    );

    Ok(())
}
