# crypt command reference

- [Quick start](#quick-start)
- [Commands](#commands)
  - [encrypt](#encrypt)
  - [decrypt](#decrypt)
- [Options](#options)
- [Passwords](#passwords)
- [Use in scripts](#use-in-scripts)
- [Files from pycrypt](#files-from-pycrypt)
- [Errors](#errors)
- [Limits](#limits)

## Quick start

```console
$ crypt encrypt notes.txt
Enter the password:
Repeat the password:
Created notes.txt.encrypted

$ crypt decrypt notes.txt.encrypted
Enter the password:
Created notes.txt
```

Nothing appears on screen while you type the password.

> **If you lose the password, the data cannot be recovered.**

The examples assume the program is named `crypt` and is on your `PATH`. If you downloaded a release file, use its name instead, for example `./crypt-macos_arm64 encrypt notes.txt`.

## Commands

```text
crypt <COMMAND> [--force] <PATH>
```

| Command | What it does |
|---|---|
| [`encrypt`](#encrypt) | Encrypts a file or folder |
| [`decrypt`](#decrypt) | Restores a file or folder |

Each command takes one path. The result is created next to that path, and the original is always kept.

### encrypt

| You encrypt | You get |
|---|---|
| A file, `notes.txt` | `notes.txt.encrypted` |
| A folder, `photos` | `photos.zip.encrypted` |

**Encrypt a file**

```sh
crypt encrypt notes.txt
```

**Encrypt a folder and everything in it**

```sh
crypt encrypt photos
```

**Encrypt a path that contains spaces**

```sh
crypt encrypt "My Documents/tax 2026.pdf"
```

**Replace an older encrypted copy**

```sh
crypt encrypt --force notes.txt
```

**Links inside a folder**

A link to a file is stored as a copy of that file. Links to folders, broken links and special files are left out, and each one is listed:

```console
$ crypt encrypt photos
Created photos.zip.encrypted
Skipped parent (link to a folder, broken link or special file)
```

> The original is not deleted. To keep only the encrypted copy, first check that it decrypts, then delete the original yourself.

### decrypt

The file name must end in `.encrypted`.

| You decrypt | You get |
|---|---|
| `notes.txt.encrypted` | The file `notes.txt` |
| `photos.zip.encrypted` | The folder `photos` |

**Decrypt a file**

```sh
crypt decrypt notes.txt.encrypted
```

**Decrypt a folder**

```sh
crypt decrypt photos.zip.encrypted
```

**Replace files that already exist**

```sh
crypt decrypt --force photos.zip.encrypted
```

For a folder, `--force` replaces files that have the same name as one in the encrypted copy. Any other files already in the folder stay.

**Check an encrypted copy without touching the original**

Decrypt it in another folder, then compare:

```sh
mkdir check
cp photos.zip.encrypted check/
crypt decrypt check/photos.zip.encrypted
diff -r photos check/photos
```

`diff` prints nothing when the two are the same. Skipped links show up as differences.

> If you encrypt a ZIP file such as `backup.zip`, decrypting it gives you the unpacked folder `backup`, not the ZIP file.

## Options

| Option | What it does |
|---|---|
| `-f`, `--force` | Replaces files that already exist |
| `-h`, `--help` | Shows the help |
| `-V`, `--version` | Shows the version |
| `--` | Treats everything after it as a path, for names that start with `-` |

```sh
crypt --version
crypt encrypt -- -draft.txt
```

## Passwords

- `encrypt` asks twice, to catch typing mistakes. `decrypt` asks once.
- An empty password is refused when encrypting.
- There is no password option, because it would be saved in your shell history.
- Use a long password. Four or more random words is a good start.

## Use in scripts

When input is piped in, the first line is used as the password and nothing is asked.

**Read the password from a file**

```sh
crypt encrypt photos < password.txt
```

**Read it from a password manager**, here the macOS Keychain

```sh
security find-generic-password -s my-backup -w | crypt encrypt photos
```

**Check whether it worked**

```sh
if crypt encrypt --force photos < password.txt; then
    echo "backup done"
else
    echo "backup failed"
fi
```

| Exit code | Meaning |
|---|---|
| `0` | It worked |
| `2` | It failed, and the reason was printed to standard error |

Avoid `echo "my password" | crypt ...` in a terminal: the password ends up in your shell history.

## Files from pycrypt

`crypt` uses the same format as [pycrypt](https://github.com/carlos-dev-research/pycrypt), so no conversion is needed:

```sh
crypt decrypt old-backup.zip.encrypted
```

`pycrypt` can also open files made by `crypt`.

## Errors

| Message | What to do |
|---|---|
| `wrong password, or the file is damaged` | Try the password again. The two cases cannot be told apart. |
| `already exists, use --force to replace it` | Move the existing file, or add `--force`. |
| `expected a file ending in .encrypted` | Check the path. If the file was renamed, restore its ending. |
| `the passwords do not match` | Run the command again and type the same password twice. |
| `the password is empty` | Enter a password, or check the file you are piping in. |
| `expected exactly one path` | Give one path, in quotes if it contains spaces. |
| `unknown command` or `unknown option` | Run `crypt --help`. |

A wrong password never creates or changes any files.

## Limits

- Files are processed in memory. Expect to need about 5 times the file size in RAM.
- Encrypted files are about a third larger than the original. Folders are compressed first, so they may end up smaller.
- The encrypted file's name is not hidden: `notes.txt.encrypted` still shows the original name.
