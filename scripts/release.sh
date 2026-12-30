#!/bin/bash
# Builds crypt for every platform, tests each binary, then fills release/.
# If any check fails, release/ is left exactly as it was.
#
# Usage: scripts/release.sh [--full]
#   By default, runs only the binaries this machine can run by itself.
#   --full   also run the others in Docker (Linux in Alpine, Windows under Wine)
#
# Needs a Mac (the macOS builds need Apple's linker), rustup and mingw-w64.
set -euo pipefail
cd "$(dirname "$0")/.."

# folder in release/ | Rust target
PLATFORMS="
windows_x86|x86_64-pc-windows-gnu
macos_x86|x86_64-apple-darwin
macos_arm64|aarch64-apple-darwin
linux_arm64|aarch64-unknown-linux-musl
linux_x86|x86_64-unknown-linux-musl
"
WINE_IMAGE=crypt-wine-test
STAGE="$PWD/target/release-stage"
VERSION="crypt $(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"

fail() { echo "error: $*" >&2; exit 1; }

full=false
case "$#:${1-}" in
    0:) ;;
    1:--full) full=true ;;
    *) fail "usage: scripts/release.sh [--full]" ;;
esac

# Every binary is called crypt, so that is the command people type.
binary_name() {
    case $1 in windows_*) echo crypt.exe ;; *) echo crypt ;; esac
}

# Can this machine run the binary without Docker?
runs_here() {
    case "$(uname -s)-$(uname -m):$1" in
        Darwin-arm64:macos_arm64) ;;
        Darwin-*:macos_x86) arch -x86_64 /usr/bin/true 2>/dev/null ;; # Rosetta on arm64
        Linux-aarch64:linux_arm64 | Linux-x86_64:linux_x86) ;;
        MINGW*-x86_64:windows_x86) ;;
        *) return 1 ;;
    esac
}

# Runs a staged binary on its own platform, inside its own scratch folder:
# execute <platform> [args...]
execute() {
    local name=$1
    shift
    local file="$name/$(binary_name "$name")"
    cd "$STAGE/work/$name"
    if runs_here "$name"; then
        "$STAGE/$file" "$@"
        return
    fi
    case $name in
        linux_arm64) container linux/arm64 arm64v8/alpine:3 "/stage/$file" "$@" ;;
        linux_x86) container linux/amd64 amd64/alpine:3 "/stage/$file" "$@" ;;
        windows_x86) container linux/amd64 "$WINE_IMAGE" wine "/stage/$file" "$@" ;;
        *) echo "no way to run $name" >&2; return 99 ;;
    esac
}

container() {
    local platform=$1
    shift
    docker run --rm -i --network none --platform "$platform" \
        -v "$STAGE:/stage:ro" -v "$PWD:/work" -w /work "$@"
}

# Checks that a staged binary starts, exits correctly, restores what it encrypts,
# and opens files made by the old pycrypt tool.
smoke_test() (
    name=$1 code=0 work="$STAGE/work/$1"
    problem() { echo "$*"; exit 1; }
    mkdir -p "$work/folder/sub"
    printf 'some text\n' > "$work/folder/sub/file.txt"
    cp -R "$work/folder" "$work/original"
    cp tests/fixtures/photos.zip.encrypted "$work/"

    out=$(execute "$name" --version < /dev/null | tr -d '\r') || problem "--version failed"
    [ "$out" = "$VERSION" ] || problem "expected '$VERSION', got '$out'"
    execute "$name" no-such-command < /dev/null > /dev/null 2>&1 || code=$?
    [ "$code" -eq 2 ] || problem "unknown command: expected exit 2, got $code"

    echo secret | execute "$name" encrypt folder || problem "encrypt failed"
    rm -r "$work/folder"
    code=0
    echo wrong | execute "$name" decrypt folder.zip.encrypted > /dev/null 2>&1 || code=$?
    [ "$code" -eq 2 ] || problem "wrong password: expected exit 2, got $code"
    [ ! -e "$work/folder" ] || problem "wrong password still created output"
    echo secret | execute "$name" decrypt folder.zip.encrypted || problem "decrypt failed"
    diff -r "$work/original" "$work/folder" || problem "the restored folder is different"

    echo "correct horse" | execute "$name" decrypt photos.zip.encrypted \
        || problem "cannot open a pycrypt file"
    [ "$(cat "$work/photos/a.txt")" = top ] || problem "pycrypt file restored wrongly"
)

echo "==> Checking tools"
for tool in cargo rustup x86_64-w64-mingw32-gcc; do
    command -v "$tool" >/dev/null || fail "$tool not found (mingw comes from: brew install mingw-w64)"
done
if $full; then docker info >/dev/null 2>&1 || fail "Docker is not running"; fi

targets=() build_flags=()
for entry in $PLATFORMS; do
    targets+=("${entry#*|}")
    build_flags+=(--target "${entry#*|}")
done
rustup target add "${targets[@]}" 2>/dev/null || fail "could not install Rust targets"

echo "==> Checking the source"
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --quiet

echo "==> Building"
cargo build --locked --release "${build_flags[@]}"
rm -rf "$STAGE"
mkdir -p "$STAGE/work"
for entry in $PLATFORMS; do
    name=${entry%|*} target=${entry#*|}
    mkdir "$STAGE/$name"
    cp "target/$target/release/$(binary_name "$name")" "$STAGE/$name/"
done

echo "==> Testing each binary"
if $full; then
    docker build --quiet --platform linux/amd64 -t "$WINE_IMAGE" - < scripts/wine.Dockerfile >/dev/null
fi
pids=() names=() tested=()
for entry in $PLATFORMS; do
    name=${entry%|*}
    names+=("$name")
    if ! $full && ! runs_here "$name"; then
        echo "    NOT RUN $name"
        continue
    fi
    smoke_test "$name" > "$STAGE/$name.log" 2>&1 &
    pids+=($!)
    tested+=("$name")
done
failed=0
for i in "${!pids[@]}"; do
    if wait "${pids[$i]}"; then
        echo "    ok      ${tested[$i]}"
    else
        echo "    FAILED  ${tested[$i]}: $(cat "$STAGE/${tested[$i]}.log")"
        failed=1
    fi
done
[ "$failed" -eq 0 ] || fail "release/ was not changed"

for name in "${names[@]}"; do
    mkdir -p "release/$name"
    mv -f "$STAGE/$name/$(binary_name "$name")" "release/$name/"
done
echo "==> $VERSION is in release/"
