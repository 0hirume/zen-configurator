use std::io::Write as _;
use std::path::Path;

use anyhow::{Context as _, Result};
use tempfile::NamedTempFile;

pub(crate) fn write(path: &Path, data: &[u8]) -> Result<()> {
    let directory = path
        .parent()
        .with_context(|| format!("{} has no parent directory", path.display()))?;

    let mut file = NamedTempFile::new_in(directory)
        .with_context(|| format!("cannot write in {}", directory.display()))?;

    file.write_all(data)
        .with_context(|| format!("cannot write {}", path.display()))?;

    file.persist(path)
        .with_context(|| format!("cannot replace {}", path.display()))?;

    Ok(())
}
