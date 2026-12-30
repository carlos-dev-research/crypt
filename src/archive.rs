//! Packs a folder into a ZIP in memory, and unpacks one.

use std::fs;
use std::io::{Cursor, Write};
use std::path::Path;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

/// Returns the ZIP and the entries left out: links to folders, broken links and
/// special files.
pub fn pack(folder: &Path) -> Result<(Vec<u8>, Vec<String>), String> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let mut skipped = Vec::new();
    add_folder(&mut zip, folder, "", &mut skipped)?;
    let data = zip.finish().map_err(|e| format!("cannot build ZIP: {e}"))?;
    Ok((data.into_inner(), skipped))
}

fn add_folder(
    zip: &mut ZipWriter<Cursor<Vec<u8>>>,
    folder: &Path,
    prefix: &str,
    skipped: &mut Vec<String>,
) -> Result<(), String> {
    let failed = |path: &Path, e: &dyn std::fmt::Display| format!("{}: {e}", path.display());
    let mut entries = fs::read_dir(folder)
        .and_then(|list| list.collect::<Result<Vec<_>, _>>())
        .map_err(|e| failed(folder, &e))?;
    entries.sort_by_key(|entry| entry.file_name());

    for entry in entries {
        let path = entry.path();
        let file_name = entry.file_name();
        let name = file_name
            .to_str()
            .ok_or_else(|| failed(&path, &"the name is not valid Unicode"))?;
        let name = format!("{prefix}{name}");
        let is_link = entry
            .file_type()
            .map_err(|e| failed(&path, &e))?
            .is_symlink();
        // Follows links, so a link to a file is stored as that file's content.
        let info = match fs::metadata(&path) {
            Ok(info) => info,
            Err(_) if is_link => {
                skipped.push(name);
                continue;
            }
            Err(e) => return Err(failed(&path, &e)),
        };
        let options = SimpleFileOptions::default()
            .compression_method(CompressionMethod::Deflated)
            .large_file(info.len() >= u64::from(u32::MAX))
            .unix_permissions(permissions(&info));

        if info.is_dir() && !is_link {
            let name = format!("{name}/");
            zip.add_directory(name.as_str(), options)
                .map_err(|e| failed(&path, &e))?;
            add_folder(zip, &path, &name, skipped)?;
        } else if info.is_file() {
            let data = fs::read(&path).map_err(|e| failed(&path, &e))?;
            zip.start_file(name.as_str(), options)
                .map_err(|e| failed(&path, &e))?;
            zip.write_all(&data).map_err(|e| failed(&path, &e))?;
        } else {
            skipped.push(name);
        }
    }
    Ok(())
}

#[cfg(unix)]
fn permissions(info: &fs::Metadata) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    info.permissions().mode() & 0o777
}

#[cfg(not(unix))]
fn permissions(info: &fs::Metadata) -> u32 {
    if info.is_dir() { 0o755 } else { 0o644 }
}

pub fn is_zip(data: &[u8]) -> bool {
    ZipArchive::new(Cursor::new(data)).is_ok()
}

/// Unpacks into `folder`, creating it if needed. The zip crate refuses entries
/// that would land outside `folder`.
pub fn unpack(data: &[u8], folder: &Path) -> Result<(), String> {
    fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    ZipArchive::new(Cursor::new(data))
        .and_then(|mut zip| zip.extract(folder))
        .map_err(|e| format!("cannot unpack into {}: {e}", folder.display()))
}
