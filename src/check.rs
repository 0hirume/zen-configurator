use std::collections::BTreeSet;
use std::fs;
use std::io::Read as _;
use std::path::Path;
use std::str::from_utf8;
use std::sync::LazyLock;

use aho_corasick::AhoCorasick;
use anyhow::{Context as _, Result};
use regex::bytes::Regex;

use crate::configuration::Configuration;
use crate::terminal;

static TOOLBAR_VERSION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"var kVersion = (\d+);").expect("valid toolbar version pattern"));

struct Scanner {
    automaton: AhoCorasick,
    names: Vec<String>,
    found: BTreeSet<usize>,
    toolbar_version: Option<u32>,
}

impl Scanner {
    fn new(names: Vec<String>) -> Result<Self> {
        let automaton = AhoCorasick::new(&names).context("cannot build the preference matcher")?;

        Ok(Self {
            automaton,
            names,
            found: BTreeSet::new(),
            toolbar_version: None,
        })
    }

    fn scan(&mut self, data: &[u8]) {
        if self.found.len() == self.names.len() {
            return;
        }

        for hit in self.automaton.find_overlapping_iter(data) {
            self.found.insert(hit.pattern().as_usize());
        }
    }

    fn scan_archive(&mut self, path: &Path) -> Result<()> {
        let file =
            fs::File::open(path).with_context(|| format!("cannot open {}", path.display()))?;

        let mut archive = zip::ZipArchive::new(file)
            .with_context(|| format!("cannot read {} as an archive", path.display()))?;

        for index in 0..archive.len() {
            let mut entry = archive.by_index(index)?;

            if entry.is_dir() {
                continue;
            }

            let mut data = Vec::with_capacity(usize::try_from(entry.size()).unwrap_or(0));

            if entry.read_to_end(&mut data).is_err() {
                continue;
            }

            let is_toolbar_source = entry
                .name()
                .is_ok_and(|name| name.ends_with("CustomizableUI.sys.mjs"));

            if is_toolbar_source && let Some(captures) = TOOLBAR_VERSION.captures(&data) {
                self.toolbar_version = from_utf8(&captures[1])
                    .ok()
                    .and_then(|digits| digits.parse().ok());
            }

            self.scan(&data);
        }

        Ok(())
    }
}

pub(crate) fn run(configuration: &Configuration, installation: &Path) -> Result<bool> {
    let mut names: BTreeSet<String> = configuration.base.preferences.keys().cloned().collect();

    let mut versions: BTreeSet<u32> = configuration
        .base
        .toolbar
        .current_version
        .into_iter()
        .collect();

    for preset in configuration.profiles.values() {
        names.extend(preset.preferences.keys().cloned());
        versions.extend(preset.toolbar.current_version);
    }

    let names: Vec<String> = names.into_iter().collect();

    println!("{} {}", terminal::bold("Scanning"), installation.display());

    let mut scanner = Scanner::new(names.clone())?;

    let library = installation.join("libxul.so");

    if library.is_file() {
        let data =
            fs::read(&library).with_context(|| format!("cannot read {}", library.display()))?;

        scanner.scan(&data);
    }

    for archive in [
        installation.join("omni.ja"),
        installation.join("browser").join("omni.ja"),
    ] {
        if archive.is_file() {
            scanner.scan_archive(&archive)?;
        }
    }

    let missing: Vec<&String> = names
        .iter()
        .enumerate()
        .filter(|(index, _)| !scanner.found.contains(index))
        .map(|(_, name)| name)
        .collect();

    let mut clean = true;

    println!(
        "preferences  {} checked, {} not referenced by this Zen",
        names.len(),
        missing.len()
    );

    for name in &missing {
        println!("  {} {name}", terminal::red("-"));
        clean = false;
    }

    match scanner.toolbar_version {
        Some(current) => {
            for version in &versions {
                if *version != current {
                    println!(
                        "toolbar      current_version = {version}, this Zen uses {}",
                        terminal::yellow(&current.to_string())
                    );

                    clean = false;
                }
            }
        }

        None if !versions.is_empty() => {
            println!(
                "toolbar      {}",
                terminal::yellow("cannot read this Zen's toolbar version")
            );
        }

        None => {}
    }

    if clean {
        println!("{}", terminal::green("configuration matches this Zen"));
    }

    Ok(clean)
}
