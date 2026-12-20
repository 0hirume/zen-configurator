use std::fs;
use std::io::{Cursor, Read as _};
use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result, bail};
use serde_json::Value;
use sha2::{Digest as _, Sha256};

use super::client::ResolvedAddon;
use crate::atomic;

fn hexadecimal(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<Vec<_>>()
        .concat()
}

fn manifest_id(archive: &[u8]) -> Result<Option<String>> {
    let mut archive =
        zip::ZipArchive::new(Cursor::new(archive)).context("not a valid XPI archive")?;

    let mut file = archive
        .by_name("manifest.json")
        .context("XPI has no manifest.json")?;

    let mut text = String::new();

    file.read_to_string(&mut text)
        .context("cannot read manifest.json")?;

    let manifest: Value = serde_json::from_str(text.trim_start_matches('\u{feff}'))
        .context("manifest.json is not valid JSON")?;

    Ok([
        "/browser_specific_settings/gecko/id",
        "/applications/gecko/id",
    ]
    .iter()
    .find_map(|pointer| manifest.pointer(pointer).and_then(Value::as_str))
    .map(str::to_string))
}

pub(crate) fn install(profile: &Path, addon: &ResolvedAddon, bytes: &[u8]) -> Result<PathBuf> {
    if let Some(expected) = &addon.sha256 {
        let actual = hexadecimal(&Sha256::digest(bytes));

        if !actual.eq_ignore_ascii_case(expected) {
            bail!(
                "checksum mismatch for {}: expected {expected}, got {actual}",
                addon.label
            );
        }
    }

    if let Some(found) = manifest_id(bytes)?
        && found != addon.id
    {
        bail!("{} declares id {found}, expected {}", addon.label, addon.id);
    }

    let directory = profile.join("extensions");

    fs::create_dir_all(&directory)
        .with_context(|| format!("cannot create {}", directory.display()))?;

    let path = directory.join(format!("{}.xpi", addon.id));
    atomic::write(&path, bytes)?;

    Ok(path)
}
