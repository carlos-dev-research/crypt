//! The encrypt and decrypt commands: choosing names, reading and writing files.

use crate::{archive, cipher};
use std::ffi::OsString;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

const EXTENSION: &str = "encrypted";

pub fn encrypt(
    path: &Path,
    force: bool,
    password: impl FnOnce() -> Result<String, String>,
) -> Result<String, String> {
    // Gives paths such as "." a real name to build the output name from.
    let path = if path.file_name().is_some() {
        path.to_path_buf()
    } else {
        fs::canonicalize(path).map_err(|e| failed(path, e))?
    };
    let info = fs::metadata(&path).map_err(|e| failed(&path, e))?;
    if path.file_name().is_none() || !(info.is_dir() || info.is_file()) {
        return Err(failed(&path, "not a regular file or folder"));
    }
    let suffix = if info.is_dir() {
        ".zip.encrypted"
    } else {
        ".encrypted"
    };
    let output = with_suffix(&path, suffix);
    check_free(&output, force)?;

    let password = password()?;
    if password.is_empty() {
        return Err("the password is empty".into());
    }
    let (data, skipped) = if info.is_dir() {
        archive::pack(&path)?
    } else {
        (fs::read(&path).map_err(|e| failed(&path, e))?, Vec::new())
    };
    write_file(&output, &cipher::encrypt(&data, &password)?)?;

    let mut message = format!("Created {}", output.display());
    for name in skipped {
        message += &format!("\nSkipped {name} (link to a folder, broken link or special file)");
    }
    Ok(message)
}

pub fn decrypt(
    path: &Path,
    force: bool,
    password: impl FnOnce() -> Result<String, String>,
) -> Result<String, String> {
    if path.extension().is_none_or(|e| e != EXTENSION) {
        return Err(failed(path, "expected a file ending in .encrypted"));
    }
    let sealed = fs::read(path).map_err(|e| failed(path, e))?;
    let file = path.with_extension("");
    let folder = (file.extension().is_some_and(|e| e == "zip")).then(|| file.with_extension(""));
    check_free(folder.as_ref().unwrap_or(&file), force)?;

    let data = cipher::decrypt(&sealed, &password()?)?;
    match folder {
        Some(folder) if archive::is_zip(&data) => {
            let existed = folder.exists();
            if let Err(e) = archive::unpack(&data, &folder) {
                if !existed {
                    let _ = fs::remove_dir_all(&folder);
                }
                return Err(e);
            }
            Ok(format!("Created {}", folder.display()))
        }
        _ => {
            check_free(&file, force)?;
            write_file(&file, &data)?;
            Ok(format!("Created {}", file.display()))
        }
    }
}

fn failed(path: &Path, reason: impl std::fmt::Display) -> String {
    format!("{}: {reason}", path.display())
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = OsString::from(path.file_name().unwrap_or_default());
    name.push(suffix);
    path.with_file_name(name)
}

fn check_free(output: &Path, force: bool) -> Result<(), String> {
    if !force && output.symlink_metadata().is_ok() {
        return Err(failed(output, "already exists, use --force to replace it"));
    }
    Ok(())
}

/// Writes to a temporary file first, so a failure never leaves half a file or
/// destroys the one being replaced.
fn write_file(output: &Path, data: &[u8]) -> Result<(), String> {
    let partial = with_suffix(output, ".partial");
    let mut file = fs::File::create_new(&partial).map_err(|e| failed(&partial, e))?;
    let result = file.write_all(data).and_then(|()| file.sync_all());
    drop(file);
    result
        .and_then(|()| fs::rename(&partial, output))
        .map_err(|e| {
            let _ = fs::remove_file(&partial);
            failed(output, e)
        })
}
