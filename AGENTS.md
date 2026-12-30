# crypt

Guide for AI agents and contributors. Keep it plain and short.

RULE: this file must match the code. When a change affects the purpose, scope,
file layout, commands, dependencies or release process, update this file in the same change.

## Purpose

A simple command-line tool for cryptographic operations on files and folders.
It replaces the older pycrypt (github.com/carlos-dev-research/pycrypt) and reads
and writes the same file format.
It ships as one self-contained executable per platform.

## Scope

In scope:
- Cryptographic operations on files and folders, run from the command line

Out of scope:
- Graphical interface, network features, background services
- Inventing new cryptographic algorithms

## Status

Working:
- crypt encrypt PATH: writes PATH.encrypted, or PATH.zip.encrypted for a folder
- crypt decrypt PATH: restores the file or folder next to the encrypted file
- --force, --help, --version

Behavior to keep:
- The original is never deleted.
- Existing files are not replaced without --force. With --force, a folder is
  merged into: files in the archive replace existing ones, others stay.
- The password is asked for twice when encrypting and once when decrypting. If
  stdin is not a terminal, its first line is the password. There is no password
  argument on purpose: it would show up in shell history and process lists.
- A wrong password creates no output.
- Links to files are stored as the file's content. Links to folders, broken
  links and special files are skipped and listed in the output.
- Decrypting NAME.zip.encrypted always unpacks to the folder NAME, even if a ZIP
  file was encrypted, because the format cannot tell the two apart.

Known limits:
- The whole input is held in memory. Expect to need about 5 times its size in RAM.
- 100000 PBKDF2 rounds is low by current standards. It is fixed by the pycrypt
  format, so raising it needs a new, versioned format.

## File format

16-byte random salt, then a Fernet token (AES-128-CBC and HMAC-SHA256, base64).
Fernet key: PBKDF2-HMAC-SHA256(password as UTF-8, salt, 100000 rounds, 32 bytes).
A folder is packed as a ZIP first, with paths relative to the folder.
Do not change this: existing files would become unreadable.

## File layout

AGENTS.md                 this file
CLAUDE.md                 imports AGENTS.md, holds no content of its own
README.md                 short public description
CLI.md                    short user guide: one simple example per command
Cargo.toml                package manifest, version number, release settings
Cargo.lock                exact dependency versions, written by cargo, committed
.cargo/config.toml        linker settings for the Linux targets
src/main.rs               entry point: arguments, password prompt, printing, exit code
src/lib.rs                help text and argument parsing, run() returns text or an error
src/files.rs              encrypt and decrypt commands: names, reading, writing
src/cipher.rs             password encryption of bytes, defines the file format
src/archive.rs            folder to ZIP in memory, and back
tests/cli.rs              runs the compiled program as a user would
tests/fixtures/           files made by the original pycrypt, password "correct horse"
scripts/release.sh        builds every platform, runs tests, fills release/
scripts/publish.sh        runs release.sh, uploads a draft to GitHub Releases
scripts/wine.Dockerfile   image that runs the Windows build during release tests
release/                  finished binaries, written only by scripts/release.sh, ignored by git
target/                   build output, ignored by git

## Code rules

- Logic goes in the library (src/lib.rs and its modules). main.rs stays thin.
- Cryptography stays in src/cipher.rs, file handling in src/files.rs.
- Use as few dependencies as possible. Prefer the standard library.
- Exception: never hand-write cryptography for real use. Use an established
  crate, and record it with its reason under Dependencies.
- Dependencies must be pure Rust, or cross-compiling will need more tools.
- File paths are OsString or Path, never assumed to be valid UTF-8.
- Results go to stdout, errors to stderr. Exit code 0 is success, 2 is an error.
- Every command needs a test in tests/cli.rs.
- When a command or option changes, update the help text and CLI.md. Keep CLI.md
  short: one example per command, no sample output.

## Dependencies

fernet      the encryption format, with its pure-Rust backend (not OpenSSL)
pbkdf2      turns the password into a key
sha2        hash used by pbkdf2
getrandom   secure random salt
base64      encodes the key the way fernet expects it
rpassword   password prompt that hides typing
zip         packs folders, with only the deflate feature enabled

base64, getrandom, pbkdf2 and sha2 are held at the versions fernet uses.

## Commands

cargo run -- --help                          run during development
cargo test                                   run the tests
cargo fmt                                    format
cargo clippy --all-targets -- -D warnings    lint
scripts/release.sh                           build all, test locally, copy to release/
scripts/release.sh --full                    same, and test every platform in Docker
scripts/publish.sh                           upload a draft to GitHub Releases

## Release

release/ has one folder per platform. The program is always named crypt, so the
command is the same everywhere. "x86" means 64-bit (x86_64).

release/windows_x86/crypt.exe   x86_64-pc-windows-gnu
release/macos_x86/crypt         x86_64-apple-darwin
release/macos_arm64/crypt       aarch64-apple-darwin
release/linux_arm64/crypt       aarch64-unknown-linux-musl
release/linux_x86/crypt         x86_64-unknown-linux-musl

scripts/release.sh works in this order:
1. Check formatting, lints and tests on this machine.
2. Build all five targets.
3. Run the binaries this machine can run by itself. The rest show as NOT RUN.
4. Copy to release/ only if every test passes. Otherwise release/ is unchanged.

scripts/release.sh --full also runs the others in Docker: Linux in Alpine
containers, Windows under Wine. Use it before publishing; publish.sh does.

Step 3 checks the version, exit codes, a folder round trip, a wrong password and
opening a pycrypt file. Extend smoke_test() in the script with each new command.

Requirements: a Mac, rustup and mingw-w64 (brew install mingw-w64). Rosetta to run
the macos_x86 build on Apple Silicon. Docker only for --full; it uses the active
Docker context unless DOCKER_CONTEXT is set.

To publish: raise version in Cargo.toml, run cargo check, commit, push, then run
scripts/publish.sh. It needs a clean, pushed commit and the gh tool logged in. It
uploads one archive per platform folder (.zip for Windows, .tar.gz for the rest)
and SHA256SUMS as a hidden draft. Making the draft
public is a separate manual command, which the script prints.
