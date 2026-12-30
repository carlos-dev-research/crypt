# crypt

Encrypt and decrypt files and folders with a password. One small executable, with nothing else to install.

## Install

Download the file for your system from [Releases](https://github.com/carlos-dev-research/crypt/releases). On macOS and Linux, make it executable with `chmod +x`.

## Usage

```sh
crypt encrypt notes.txt              # creates notes.txt.encrypted
crypt decrypt notes.txt.encrypted    # restores notes.txt

crypt encrypt photos                 # creates photos.zip.encrypted
crypt decrypt photos.zip.encrypted   # restores the photos folder
```

- You are asked for the password. **If you lose it, the data cannot be recovered.**
- The original is kept, so delete it yourself if you no longer want an unencrypted copy.
- Existing files are not replaced unless you add `--force`.
- Files are processed in memory, so expect to need about 5 times the file size in RAM.
- Files made with [pycrypt](https://github.com/carlos-dev-research/pycrypt) can be opened, and the other way round.

See the [command reference](CLI.md) for every command, option and error, with examples.

## Build

```sh
cargo build --release
```

The program is written to `target/release/crypt`.
