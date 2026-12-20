use std::io::{Cursor, Write as _};

use zip::ZipWriter;
use zip::write::SimpleFileOptions;

use super::{ResolvedAddon, install, is_present};
use crate::fixture;

fn archive(manifest: &str) -> Vec<u8> {
    let mut buffer = Cursor::new(Vec::new());

    {
        let mut writer = ZipWriter::new(&mut buffer);

        writer
            .start_file("manifest.json", SimpleFileOptions::default())
            .unwrap();

        writer.write_all(manifest.as_bytes()).unwrap();
        writer.finish().unwrap();
    }

    buffer.into_inner()
}

fn addon(id: &str, sha256: Option<&str>) -> ResolvedAddon {
    ResolvedAddon {
        id: id.into(),
        label: id.into(),
        url: String::new(),
        sha256: sha256.map(str::to_string),
    }
}

#[test]
fn install_rejects_a_mismatched_identifier_and_checksum() {
    let bytes = archive(&fixture::read("addons/manifest.json"));
    let directory = tempfile::tempdir().unwrap();

    install(directory.path(), &addon("other@id", None), &bytes).unwrap_err();
    install(directory.path(), &addon("real@id", Some("00")), &bytes).unwrap_err();

    let path = install(directory.path(), &addon("real@id", None), &bytes).unwrap();

    assert!(path.ends_with("extensions/real@id.xpi"));
    assert!(is_present(directory.path(), "real@id").unwrap());
}
