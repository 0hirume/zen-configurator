mod model;
mod resolved;

#[cfg(test)]
mod tests;

pub(crate) use model::{
    AddonSpecification, Configuration, DetailedAddon, PreferenceValue, Preset, Theme, Toolbar,
};

pub(crate) use resolved::ResolvedProfile;
