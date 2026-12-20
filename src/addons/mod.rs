mod archive;
mod client;
mod profile;

#[cfg(test)]
mod tests;

pub(crate) use archive::install;
pub(crate) use client::{Client, ResolvedAddon};
pub(crate) use profile::{installed, is_present, slug_from_source};
