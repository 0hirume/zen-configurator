//! Declarative Zen Browser profiles from TOML.

mod addons;
mod atomic;
mod check;
mod command;
mod configuration;
mod directory;

#[cfg(test)]
mod fixture;

mod import;
mod plan;
mod preferences;
mod session;
mod terminal;

use std::process::ExitCode;

fn main() -> ExitCode {
    match command::run() {
        Ok(code) => code,

        Err(error) => {
            eprintln!("{} {error:#}", terminal::failure("error:"));

            ExitCode::FAILURE
        }
    }
}
