use std::fs;
use std::path::Path;

use anyhow::{Context as _, Result, bail};
use lz4_flex::block;
use serde_json::Value;

use crate::atomic;

const FILE: &str = "zen-sessions.jsonlz4";
const MAGIC: &[u8; 8] = b"mozLz40\0";

pub(crate) fn decode(data: &[u8]) -> Result<Value> {
    if data.len() < 12 || &data[..8] != MAGIC {
        bail!("not a mozlz4 file");
    }

    let size = u32::from_le_bytes([data[8], data[9], data[10], data[11]]) as usize;

    let raw = block::decompress(&data[12..], size).context("cannot decompress the session")?;

    serde_json::from_slice(&raw).context("the session is not valid JSON")
}

pub(crate) fn encode(session: &Value) -> Result<Vec<u8>> {
    let raw = serde_json::to_vec(session)?;
    let compressed = block::compress(&raw);
    let mut output = Vec::with_capacity(12 + compressed.len());

    output.extend_from_slice(MAGIC);

    output.extend_from_slice(
        &u32::try_from(raw.len())
            .context("session is too large")?
            .to_le_bytes(),
    );

    output.extend_from_slice(&compressed);

    Ok(output)
}

pub(crate) fn read(profile: &Path) -> Result<Option<Value>> {
    let path = profile.join(FILE);

    if !path.is_file() {
        return Ok(None);
    }

    let data = fs::read(&path).with_context(|| format!("cannot read {}", path.display()))?;

    decode(&data)
        .map(Some)
        .with_context(|| format!("cannot decode {}", path.display()))
}

pub(crate) fn write(profile: &Path, session: &Value) -> Result<()> {
    atomic::write(&profile.join(FILE), &encode(session)?)
}
