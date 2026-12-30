//! Command handling for the `crypt` CLI. `main.rs` only does input and output.

mod archive;
mod cipher;
mod files;

use std::ffi::OsString;
use std::path::Path;

const HELP: &str = "\
crypt - encrypt and decrypt files and folders with a password

Usage: crypt <COMMAND> [--force] <PATH>

Commands:
  encrypt <PATH>   Write PATH.encrypted, or PATH.zip.encrypted for a folder
  decrypt <PATH>   Restore the file or folder from a .encrypted file

Options:
  -f, --force      Replace files that already exist
  -h, --help       Show this help
  -V, --version    Show the version

The original is always kept. The password is asked for, or read from the first
line of standard input when it is piped in. A lost password cannot be recovered.";

/// Runs the CLI with `args` (program name excluded) and returns the text to print.
///
/// `read_password` is called only once the command is known to be valid. Its
/// argument says whether to ask twice, to catch typing mistakes.
pub fn run(
    args: &[OsString],
    read_password: impl FnOnce(bool) -> Result<String, String>,
) -> Result<String, String> {
    let mut force = false;
    let mut options_ended = false;
    let mut words = Vec::new();
    for arg in args {
        match arg.to_str() {
            _ if options_ended => words.push(arg),
            Some("--") => options_ended = true,
            Some("-h" | "--help") => return Ok(HELP.to_string()),
            Some("-V" | "--version") => return Ok(format!("crypt {}", env!("CARGO_PKG_VERSION"))),
            Some("-f" | "--force") => force = true,
            Some(option) if option.starts_with('-') => {
                return Err(format!("unknown option '{option}', try 'crypt --help'"));
            }
            _ => words.push(arg),
        }
    }

    let Some((command, paths)) = words.split_first() else {
        return Ok(HELP.to_string());
    };
    let encrypting = match command.to_str() {
        Some("encrypt") => true,
        Some("decrypt") => false,
        _ => {
            return Err(format!(
                "unknown command '{}', try 'crypt --help'",
                command.to_string_lossy()
            ));
        }
    };
    let [path] = paths else {
        return Err("expected exactly one path, try 'crypt --help'".into());
    };
    let path = Path::new(path);
    if encrypting {
        files::encrypt(path, force, || read_password(true))
    } else {
        files::decrypt(path, force, || read_password(false))
    }
}
