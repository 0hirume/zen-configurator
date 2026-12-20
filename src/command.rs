use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context as _, Result, bail};
use clap::{Parser, Subcommand};

use crate::addons::Client;
use crate::check;
use crate::configuration::Configuration;
use crate::directory::{self, Profile};
use crate::import;
use crate::plan::Plan;
use crate::terminal;

#[derive(Parser)]
#[command(
    name = "zen-configurator",
    version,
    about = "Declarative Zen Browser profiles"
)]
struct Arguments {
    #[arg(short, long, global = true, env = "ZEN_CONFIGURATOR_CONFIG")]
    config: Option<PathBuf>,

    #[arg(short, long, global = true, env = "ZEN_DIRECTORY")]
    directory: Option<PathBuf>,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    #[command(about = "List the Zen profiles and which configuration profile targets them")]
    Profiles,

    #[command(about = "Write a configuration from the existing Zen profiles")]
    Import {
        #[arg(short, long, default_value = "zen-config.toml")]
        output: PathBuf,
        #[arg(long)]
        force: bool,
    },

    #[command(about = "Check the configuration against the installed Zen")]
    Check {
        #[arg(short, long)]
        installation: Option<PathBuf>,
    },

    #[command(about = "Print the JSON Schema of the configuration")]
    Schema,

    #[command(about = "Show what apply would change")]
    Diff {
        profiles: Vec<String>,
        #[arg(long, help = "Zen profile to target; requires exactly one profile")]
        to: Option<String>,
    },

    #[command(about = "Apply configuration profiles to Zen profiles")]
    Apply {
        profiles: Vec<String>,
        #[arg(long, help = "Zen profile to target; requires exactly one profile")]
        to: Option<String>,
    },
}

fn configuration_path(explicit: Option<&Path>) -> Result<PathBuf> {
    if let Some(path) = explicit {
        return Ok(path.to_path_buf());
    }

    let local = PathBuf::from("zen-config.toml");

    if local.is_file() {
        return Ok(local);
    }

    if let Some(base) = dirs::config_dir() {
        let path = base.join("zen-configurator").join("config.toml");

        if path.is_file() {
            return Ok(path);
        }
    }

    bail!("no configuration found; pass --config or create zen-config.toml")
}

struct Target {
    name: String,
    profile: Profile,
}

fn targets(
    configuration: &Configuration,
    selection: &[String],
    to: Option<&str>,
    profiles: &[Profile],
) -> Result<Vec<Target>> {
    let names = configuration.select(selection)?;

    if to.is_some() && names.len() != 1 {
        bail!("--to needs exactly one configuration profile");
    }

    let mut targets: Vec<Target> = Vec::new();

    for name in names {
        let preset = configuration
            .lookup(&name)
            .map(|(_, preset)| preset)
            .with_context(|| format!("unknown profile {name}"))?;

        let explicit = to
            .map(str::to_string)
            .or_else(|| preset.zen_profile.clone());

        let query = explicit.clone().unwrap_or_else(|| name.clone());

        match directory::find_profile(profiles, &query) {
            Ok(profile) => {
                if let Some(existing) = targets
                    .iter()
                    .find(|target| target.profile.path == profile.path)
                {
                    bail!(
                        "{} and {name} both target the Zen profile {}",
                        existing.name,
                        profile.name
                    );
                }

                targets.push(Target {
                    name,
                    profile: profile.clone(),
                });
            }

            Err(error) if explicit.is_none() && selection.is_empty() => {
                println!(
                    "{} {name}: {error:#}; set zen_profile or use --to",
                    terminal::yellow("skipped")
                );
            }

            Err(error) => return Err(error.context(format!("profile {name}"))),
        }
    }

    Ok(targets)
}

fn plans(configuration: &Configuration, targets: &[Target], client: &Client) -> Result<Vec<Plan>> {
    targets
        .iter()
        .map(|target| {
            let resolved = configuration.resolve(&target.name)?;

            Plan::build(&target.name, &resolved, &target.profile, client)
                .with_context(|| format!("profile {}", target.name))
        })
        .collect()
}

fn list_profiles(arguments: &Arguments) -> Result<ExitCode> {
    let directory = directory::zen_directory(arguments.directory.as_deref())?;
    let profiles = directory::profiles(&directory)?;

    let configuration = configuration_path(arguments.config.as_deref())
        .and_then(|path| Configuration::load(&path))
        .ok();

    let mut owners: BTreeMap<String, Vec<String>> = BTreeMap::new();

    if let Some(configuration) = &configuration {
        for (name, preset) in &configuration.profiles {
            let query = preset.zen_profile.clone().unwrap_or_else(|| name.clone());

            if let Ok(profile) = directory::find_profile(&profiles, &query) {
                owners
                    .entry(profile.name.clone())
                    .or_default()
                    .push(name.clone());
            }
        }
    }

    println!("{}", terminal::dim(&directory.display().to_string()));

    for profile in &profiles {
        let state = if directory::is_running(&profile.path) {
            terminal::yellow("running")
        } else if directory::has_launched(&profile.path) {
            "idle".to_string()
        } else {
            terminal::dim("never launched")
        };

        let targeted = owners
            .get(&profile.name)
            .map_or_else(String::new, |names| format!("  <- {}", names.join(", ")));

        println!("{:<12} {state}{targeted}", terminal::bold(&profile.name));
    }

    Ok(ExitCode::SUCCESS)
}

pub(crate) fn run() -> Result<ExitCode> {
    let arguments = Arguments::parse();

    match &arguments.command {
        Command::Profiles => list_profiles(&arguments),

        Command::Import { output, force } => {
            let directory = directory::zen_directory(arguments.directory.as_deref())?;
            import::run(&directory, output, *force, &Client::new())?;

            Ok(ExitCode::SUCCESS)
        }

        Command::Schema => {
            println!(
                "{}",
                serde_json::to_string_pretty(&schemars::schema_for!(Configuration))?
            );

            Ok(ExitCode::SUCCESS)
        }

        Command::Check { installation } => {
            let configuration =
                Configuration::load(&configuration_path(arguments.config.as_deref())?)?;

            let installation = directory::installation(installation.as_deref())?;

            Ok(if check::run(&configuration, &installation)? {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            })
        }

        Command::Diff { profiles, to } => {
            let configuration =
                Configuration::load(&configuration_path(arguments.config.as_deref())?)?;

            let directory = directory::zen_directory(arguments.directory.as_deref())?;
            let zen_profiles = directory::profiles(&directory)?;
            let selected = targets(&configuration, profiles, to.as_deref(), &zen_profiles)?;
            let client = Client::new();

            for plan in plans(&configuration, &selected, &client)? {
                plan.print();
            }

            Ok(ExitCode::SUCCESS)
        }

        Command::Apply { profiles, to } => {
            let configuration =
                Configuration::load(&configuration_path(arguments.config.as_deref())?)?;

            let directory = directory::zen_directory(arguments.directory.as_deref())?;
            let zen_profiles = directory::profiles(&directory)?;
            let selected = targets(&configuration, profiles, to.as_deref(), &zen_profiles)?;

            for target in &selected {
                if directory::is_running(&target.profile.path) {
                    bail!(
                        "Zen is running with the profile {}; close it first, it would overwrite the changes",
                        target.profile.name
                    );
                }
            }

            let client = Client::new();
            let planned = plans(&configuration, &selected, &client)?;

            for plan in &planned {
                plan.print();
            }

            let mut applied = 0;

            for plan in planned.iter().filter(|plan| plan.changed()) {
                println!("{} {}", terminal::bold("applying"), plan.name);
                plan.execute(&client)?;
                applied += 1;
            }

            if applied == 0 {
                println!("{}", terminal::green("everything is up to date"));
            }

            Ok(ExitCode::SUCCESS)
        }
    }
}
