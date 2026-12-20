use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Context as _, Result, bail};

#[derive(Debug, Clone)]
pub(crate) struct Profile {
    pub(crate) name: String,
    pub(crate) path: PathBuf,
}

fn directory_candidates() -> Result<Vec<PathBuf>> {
    let mut candidates = vec![
        dirs::config_dir()
            .context("cannot determine the configuration directory")?
            .join("zen"),
    ];

    if cfg!(target_os = "linux")
        && let Some(home) = dirs::home_dir()
    {
        candidates.push(home.join(".zen"));

        candidates.push(
            home.join(".var")
                .join("app")
                .join("app.zen_browser.zen")
                .join(".zen"),
        );
    }

    Ok(candidates)
}

pub(crate) fn zen_directory(explicit: Option<&Path>) -> Result<PathBuf> {
    if let Some(path) = explicit {
        return Ok(path.to_path_buf());
    }

    let candidates = directory_candidates()?;

    candidates
        .iter()
        .find(|candidate| candidate.join("profiles.ini").is_file())
        .cloned()
        .with_context(|| {
            format!(
                "no profiles.ini found; looked in {}",
                candidates
                    .iter()
                    .map(|candidate| candidate.display().to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })
}

fn parse_sections(text: &str) -> Vec<(String, BTreeMap<String, String>)> {
    let mut sections: Vec<(String, BTreeMap<String, String>)> = Vec::new();

    for line in text.lines() {
        let line = line.trim();

        if let Some(name) = line
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
        {
            sections.push((name.to_string(), BTreeMap::new()));
        } else if let Some((key, value)) = line.split_once('=')
            && let Some((_, values)) = sections.last_mut()
        {
            values.insert(key.trim().to_string(), value.trim().to_string());
        }
    }

    sections
}

fn is_profile_section(name: &str) -> bool {
    name.strip_prefix("Profile").is_some_and(|rest| {
        !rest.is_empty() && rest.chars().all(|character| character.is_ascii_digit())
    })
}

pub(crate) fn profiles(directory: &Path) -> Result<Vec<Profile>> {
    let file = directory.join("profiles.ini");

    let text =
        fs::read_to_string(&file).with_context(|| format!("cannot read {}", file.display()))?;

    let mut profiles: Vec<Profile> = parse_sections(&text)
        .into_iter()
        .filter(|(section, _)| is_profile_section(section))
        .filter_map(|(section, values)| {
            let path = values.get("Path")?;

            let name = values
                .get("Name")
                .cloned()
                .unwrap_or_else(|| section.trim_start_matches("Profile").to_string());

            let relative = values.get("IsRelative").is_none_or(|value| value == "1");

            let path = if relative {
                directory.join(path)
            } else {
                PathBuf::from(path)
            };

            Some(Profile { name, path })
        })
        .collect();

    profiles.sort_by_key(|profile| profile.name.to_lowercase());

    Ok(profiles)
}

pub(crate) fn find_profile<'profiles>(
    profiles: &'profiles [Profile],
    query: &str,
) -> Result<&'profiles Profile> {
    let query = query.to_lowercase();

    if let Some(profile) = profiles
        .iter()
        .find(|profile| profile.name.to_lowercase() == query)
    {
        return Ok(profile);
    }

    let prefixed: Vec<&Profile> = profiles
        .iter()
        .filter(|profile| profile.name.to_lowercase().starts_with(&query))
        .collect();

    if let [only] = prefixed.as_slice() {
        return Ok(only);
    }

    bail!(
        "no Zen profile named {query}; available: {}",
        profiles
            .iter()
            .map(|profile| profile.name.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    )
}

pub(crate) fn has_launched(profile: &Path) -> bool {
    profile.join("prefs.js").is_file()
}

pub(crate) fn is_running(profile: &Path) -> bool {
    let Ok(target) = fs::read_link(profile.join("lock")) else {
        return false;
    };

    let target = target.to_string_lossy().into_owned();

    let Some((_, process)) = target.rsplit_once('+') else {
        return true;
    };

    Command::new("kill")
        .args(["-0", process])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_or(true, |status| status.success())
}

pub(crate) fn installation(explicit: Option<&Path>) -> Result<PathBuf> {
    if let Some(path) = explicit {
        return Ok(path.to_path_buf());
    }

    let mut candidates: Vec<PathBuf> = Vec::new();

    if let Some(paths) = env::var_os("PATH") {
        for directory in env::split_paths(&paths) {
            for name in ["zen-browser", "zen"] {
                if let Ok(resolved) = directory.join(name).canonicalize()
                    && let Some(parent) = resolved.parent()
                {
                    candidates.push(parent.to_path_buf());
                }
            }
        }
    }

    candidates.extend([
        PathBuf::from("/usr/lib/zen-browser"),
        PathBuf::from("/usr/local/lib/zen-browser"),
        PathBuf::from("/opt/zen-browser"),
        PathBuf::from("/Applications/Zen Browser.app/Contents/Resources"),
    ]);

    candidates.extend(dirs::data_local_dir().map(|directory| directory.join("zen-browser")));

    candidates
        .into_iter()
        .find(|candidate| candidate.join("omni.ja").is_file())
        .context("cannot find the Zen installation; pass --installation")
}
