# crypt commands

## Encrypt a file

```sh
crypt encrypt notes.txt
```

Creates `notes.txt.encrypted`.

## Encrypt a folder

```sh
crypt encrypt photos
```

Creates `photos.zip.encrypted`.

## Decrypt

```sh
crypt decrypt notes.txt.encrypted
crypt decrypt photos.zip.encrypted
```

Restores the file or folder.

## Replace existing files

```sh
crypt encrypt --force notes.txt
crypt decrypt --force notes.txt.encrypted
```

## Use in a script

```sh
crypt encrypt photos < password.txt
```

## Help and version

```sh
crypt --help
crypt --version
```

## Good to know

- The original is never deleted.
- A lost password cannot be recovered.
