use std::time::Duration;

use anyhow::{Context as _, Result, anyhow};
use serde::Deserialize;

use crate::configuration::AddonSpecification;

const LISTING_URL: &str = "https://addons.mozilla.org/api/v5/addons/addon";
const MAXIMUM_BYTES: u64 = 200 * 1024 * 1024;

#[derive(Debug, Clone)]
pub(crate) struct ResolvedAddon {
    pub(crate) id: String,
    pub(crate) label: String,
    pub(crate) url: String,
    pub(crate) sha256: Option<String>,
}

#[derive(Deserialize)]
struct Listing {
    guid: String,
    current_version: Option<ListingVersion>,
}

#[derive(Deserialize)]
struct ListingVersion {
    file: ListingFile,
}

#[derive(Deserialize)]
struct ListingFile {
    url: String,
    hash: Option<String>,
}

pub(crate) struct Client {
    agent: ureq::Agent,
}

impl Client {
    pub(crate) fn new() -> Self {
        let configuration = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(60)))
            .build();

        Self {
            agent: ureq::Agent::new_with_config(configuration),
        }
    }

    pub(crate) fn resolve(&self, specification: &AddonSpecification) -> Result<ResolvedAddon> {
        match specification {
            AddonSpecification::Detailed(detailed) => Ok(ResolvedAddon {
                id: detailed.id.clone(),
                label: detailed.id.clone(),
                url: detailed.url.clone(),
                sha256: detailed.sha256.clone(),
            }),

            AddonSpecification::Slug(slug) => {
                let url = format!("{LISTING_URL}/{slug}/");

                let mut response = self.agent.get(&url).call().map_err(|error| match error {
                    ureq::Error::StatusCode(404) => {
                        anyhow!("Mozilla has no add-on with the slug {slug}")
                    }

                    other => anyhow!(other).context(format!("cannot look up add-on {slug}")),
                })?;

                let text = response
                    .body_mut()
                    .read_to_string()
                    .with_context(|| format!("cannot read the listing for {slug}"))?;

                let listing: Listing = serde_json::from_str(&text)
                    .with_context(|| format!("unexpected listing for {slug}"))?;

                let file = listing
                    .current_version
                    .with_context(|| format!("add-on {slug} has no published version"))?
                    .file;

                let sha256 = file
                    .hash
                    .as_deref()
                    .and_then(|hash| hash.strip_prefix("sha256:"))
                    .map(str::to_string);

                Ok(ResolvedAddon {
                    id: listing.guid,
                    label: slug.clone(),
                    url: file.url,
                    sha256,
                })
            }
        }
    }

    pub(crate) fn slug_for(&self, id: &str) -> Option<String> {
        #[derive(Deserialize)]
        struct Slugged {
            slug: String,
        }

        let encoded = id
            .replace('{', "%7B")
            .replace('}', "%7D")
            .replace('@', "%40");

        let mut response = self
            .agent
            .get(&format!("{LISTING_URL}/{encoded}/"))
            .call()
            .ok()?;

        let text = response.body_mut().read_to_string().ok()?;

        serde_json::from_str::<Slugged>(&text)
            .ok()
            .map(|slugged| slugged.slug)
    }

    pub(crate) fn download(&self, url: &str) -> Result<Vec<u8>> {
        let mut response = self
            .agent
            .get(url)
            .call()
            .with_context(|| format!("cannot download {url}"))?;

        response
            .body_mut()
            .with_config()
            .limit(MAXIMUM_BYTES)
            .read_to_vec()
            .with_context(|| format!("cannot read {url}"))
    }
}
