#!/bin/sh
# SPDX-License-Identifier: MIT OR Apache-2.0
# Build the local development checkout and install it for the current user.
set -eu

fail() {
    printf 'Turbo Bible: %s\n' "$*" >&2
    exit 1
}

need() {
    command -v "$1" >/dev/null 2>&1 ||
        fail "Missing $1. On Arch Linux, run sudo pacman -S --needed $2."
}

offline=false
case "${1:-}" in
    --offline) offline=true; export CARGO_NET_OFFLINE=true; shift ;;
    -h|--help) printf 'Usage: sh install.sh [--offline]\n'; exit ;;
esac
[ "$#" -eq 0 ] || fail 'Usage: sh install.sh [--offline]'
[ -n "${HOME:-}" ] || fail 'HOME is required.'
[ "$(id -u)" -ne 0 ] || fail 'Run this installer as your regular user.'
case "$HOME" in /*) ;; *) fail 'Use an absolute HOME path.' ;; esac

repo=$(CDPATH='' cd -P -- "$(dirname -- "$0")/.." && pwd)
cd "$repo"
pack="${TB_CHINESE_PACK:-"$repo/../turbo-bible-chinese"}/install.sh"
[ -r "$pack" ] || fail "Chinese translation pack installer is missing at $pack."
data_dir=${XDG_DATA_HOME:-"$HOME/.local/share"}/turbo-bible/translations
case "$data_dir" in /*) ;; *) fail 'Use an absolute XDG_DATA_HOME path.' ;; esac
bin_dir=$HOME/.local/bin
bin=$bin_dir/turbo-bible

need git git
need cargo rust
need rustc rust
need "${CC:-cc}" gcc
need ar binutils
need awk gawk
need sha256sum coreutils
rust_version=$(rustc --version | awk '{print $2}')
rust_min=$(awk -F '"' '/^rust-version = / { print $2; exit }' Cargo.toml)
awk -v version="$rust_version" -v minimum="$rust_min" 'BEGIN {
    split(version, v, "."); split(minimum, m, ".")
    exit !(v[1] > m[1] || (v[1] == m[1] && v[2] >= m[2]))
}' || fail "Rust $rust_min or newer is required. On Arch Linux, run sudo pacman -S --needed rust."

branch=$(git symbolic-ref --quiet --short HEAD || git rev-parse --short HEAD)
commit=$(git rev-parse --short HEAD)
git merge-base --is-ancestor b7d1843 HEAD 2>/dev/null ||
    fail "$branch ($commit) does not include the complete Chinese development version (b7d1843)."
printf 'Building %s (%s)\n' "$branch" "$commit"

pin=$(cat scripts/scrollmapper-revision)
case "$pin" in ''|*[!0123456789abcdef]*) fail 'Invalid Scrollmapper revision in CI.' ;; esac
[ "${#pin}" -eq 40 ] || fail 'Expected a full Scrollmapper revision in CI.'
assets=$repo/crates/turbo-bible-tui/assets
upstream_output=$repo/dist/translations
cache=$repo/dist/local-install-assets
target=$repo/target

kjv_hash() {
    awk -F '"' '$2 == "code" { found = ($4 == "en-kjv") }
        found && $2 == "sha256" { print $4; exit }' "$1"
}

valid_assets() {
    dir=$1
    [ -s "$dir/en-kjv.db.zst" ] && [ -s "$dir/manifest.json" ] || return 1
    [ "$(awk -F '"' '$2 == "scrollmapper_commit" {print $4; exit}' "$dir/manifest.json")" = "$pin" ] ||
        return 1
    expected=$(kjv_hash "$dir/manifest.json")
    [ "${#expected}" -eq 64 ] || return 1
    # The candidate binary also verifies the decompressed hash below.
    if command -v zstd >/dev/null 2>&1; then
        actual=$(zstd -dc "$dir/en-kjv.db.zst" | sha256sum)
        [ "${actual%% *}" = "$expected" ] || return 1
    fi
}

valid_scrollmapper() {
    [ -d "$1" ] &&
        [ "$(git -C "$1" rev-parse HEAD 2>/dev/null)" = "$pin" ] || return 1
    for input in $(awk -F '"' '/^source_json = / {print $2}' data/manifest_source.toml); do
        [ -s "$1/$input" ] || return 1
    done
    for part in 0 1 2 3 4 5 6; do
        [ -s "$1/formats/sqlite/extras/cross_references_$part.db" ] || return 1
    done
}

mkdir -p "$repo/dist"
work=$(mktemp -d "$repo/dist/.install.XXXXXXXX")
stage=
cleanup() {
    [ -z "$stage" ] || rm -rf -- "$stage"
    rm -rf -- "$work"
}
trap cleanup 0
trap 'exit 129' HUP
trap 'exit 130' INT
trap 'exit 143' TERM

if valid_assets "$assets"; then
    bundle=$assets
elif valid_assets "$upstream_output"; then
    bundle=$upstream_output
elif valid_assets "$cache"; then
    bundle=$cache
else
    scrollmapper=${TB_SCROLLMAPPER_DIR:-"$repo/data/scrollmapper-checkout"}
    if ! valid_scrollmapper "$scrollmapper"; then
        [ -z "${TB_SCROLLMAPPER_DIR:-}" ] ||
            fail "The specified Scrollmapper checkout lacks the inputs at $pin."
        cached_checkout=$repo/dist/scrollmapper-$pin
        if valid_scrollmapper "$cached_checkout" ||
            [ -e "$scrollmapper" ] || [ -L "$scrollmapper" ]; then
            scrollmapper=$cached_checkout
        fi
        if ! valid_scrollmapper "$scrollmapper"; then
            [ "$offline" = false ] ||
                fail "Offline build requires the embedded assets or Scrollmapper inputs at $pin."
            if [ -e "$scrollmapper" ] || [ -L "$scrollmapper" ]; then
                fail "Scrollmapper cache is incomplete at $scrollmapper. Supply TB_SCROLLMAPPER_DIR."
            fi
            printf 'Fetching Scrollmapper %s\n' "$pin"
            checkout=$work/scrollmapper
            git init --quiet "$checkout"
            git -C "$checkout" remote add origin https://github.com/scrollmapper/bible_databases.git
            git -C "$checkout" sparse-checkout set formats/json formats/sqlite/extras
            git -C "$checkout" fetch --depth 1 --filter=blob:none origin "$pin"
            git -C "$checkout" checkout --quiet --detach FETCH_HEAD
            valid_scrollmapper "$checkout" || fail 'The fetched Scrollmapper checkout is incomplete.'
            mv -- "$checkout" "$scrollmapper"
        fi
    fi
    printf 'Preparing embedded data with the upstream Cargo recipes\n'
    # A partial checkout can have the commit and all build inputs but
    # lack unrelated Git trees. Read the timestamp from the commit alone.
    SOURCE_DATE_EPOCH="${SOURCE_DATE_EPOCH:-$(git -C "$scrollmapper" log -1 --format=%ct HEAD)}" \
        cargo run --locked --release --target-dir "$target" -p turbo-bible-data -- build \
        --scrollmapper "$scrollmapper" --manifest data/manifest_source.toml --out "$work/db"
    cargo run --locked --release --target-dir "$target" -p turbo-bible-data -- compress \
        --in "$work/db" --out "$work/translations"
    valid_assets "$work/translations" || fail 'The data pipeline produced an invalid asset pair.'
    mkdir -p "$cache"
    mv -- "$work/translations/"* "$cache/"
    bundle=$cache
fi

# Stage the ignored KJV blob at the upstream include_bytes! path. The
# checked-in manifest still supplies the upstream catalogue for downloads.
if ! cmp -s "$bundle/en-kjv.db.zst" "$assets/en-kjv.db.zst"; then
    cp -- "$bundle/en-kjv.db.zst" "$work/en-kjv.db.zst"
    mv -- "$work/en-kjv.db.zst" "$assets/en-kjv.db.zst"
fi
TB_CJK_TAG=$(git describe --tags --match 'v*-cjk.*' --abbrev=0 2>/dev/null ||
    printf 'v0.3.0-cjk.1')
export TB_CJK_TAG TB_LOCAL_ASSET_MANIFEST="$bundle/manifest.json" TB_LOCAL_SOURCE_INSTALL=1
cargo build --locked --release --target-dir "$target" -p turbo-bible --bin turbo-bible

mkdir -p "$bin_dir"
stage=$(mktemp -d "$bin_dir/.turbo-bible.XXXXXXXX")
install -m 755 "$target/release/turbo-bible" "$stage/turbo-bible"
candidate=$stage/turbo-bible
version=$("$candidate" --version)
help=$("$candidate" --help)
case "$help" in
    *--language*zh-CN*zh-TW*) ;;
    *) fail 'The built binary is missing the Chinese interface options.' ;;
esac
"$candidate" install --translations-dir "$stage/verify"
actual=$(sha256sum < "$stage/verify/en-kjv.db")
[ "${actual%% *}" = "$(kjv_hash "$bundle/manifest.json")" ] ||
    fail 'The embedded English KJV did not match its manifest.'

# Run the separate pack with the verified candidate. The pack skips installed
# editions and publishes missing ones without overwriting existing files.
if [ "$offline" = true ]; then set -- --offline; fi
plan=$(PATH="$stage:$PATH" sh "$pack" --all --dry-run "$@")
case "$plan" in *'Would import via bundle'*) need gzip gzip ;; esac
case "$plan" in
    *'Would import via local'*|*'Would import via online'*)
        need unzip unzip
        ;;
esac
case "$plan" in
    *'Would import via online'*)
        command -v wget >/dev/null 2>&1 || need curl curl
        ;;
esac
if ! PATH="$stage:$PATH" sh "$pack" --all "$@" > "$work/pack.log" 2>&1; then
    cat "$work/pack.log" >&2
    fail 'The Chinese translation pack did not finish.'
fi
for code in zh-cuvs zh-cuvt zh-occbs zh-occbt zh-cnvs zh-cnvt; do
    db=$data_dir/$code.db
    [ -r "$db" ] || fail "Missing $code. Supply its translation data or rerun with network access."
    [ "$(dd if="$db" bs=15 count=1 2>/dev/null)" = 'SQLite format 3' ] ||
        fail "Invalid SQLite database at $db. The existing file was preserved."
    if command -v sqlite3 >/dev/null 2>&1; then
        [ "$(sqlite3 -readonly "$db" "SELECT code FROM meta WHERE EXISTS
            (SELECT 1 FROM verse WHERE book='GEN' AND chapter=1 AND verse=11);")" = "$code" ] ||
            fail "Could not verify $code at $db. The existing file was preserved."
    fi
done

add_bin_to_path() {
    grep -Fqx '# Turbo Bible user-local PATH' "$1" 2>/dev/null && return
    cat >> "$1" <<'EOF_PATH'

# Turbo Bible user-local PATH
case "$PATH" in
    "$HOME/.local/bin"|"$HOME/.local/bin:"*) ;;
    *) export PATH="$HOME/.local/bin:$PATH" ;;
esac
EOF_PATH
}

# Use the regular login shell's startup files when ~/.local/bin does
# not win. A new shell is needed because a child cannot change its parent.
resolved=$(command -v turbo-bible || :)
login_shell=${SHELL:-/bin/sh}
path_changed=false
case "$resolved:$PATH" in
    "$bin:"*|":$bin_dir:"*|":$bin_dir") ;;
    *)
        case "${login_shell##*/}" in
            bash)
                login=$HOME/.profile
                for profile in "$HOME/.bash_profile" "$HOME/.bash_login"; do
                    if [ -r "$profile" ]; then login=$profile; break; fi
                done
                add_bin_to_path "$HOME/.bashrc"
                add_bin_to_path "$login"
                ;;
            zsh) add_bin_to_path "${ZDOTDIR:-"$HOME"}/.zshrc" ;;
            sh|dash|ksh|'') add_bin_to_path "$HOME/.profile" ;;
            *) fail "Add $bin_dir first on PATH in your login shell and rerun." ;;
        esac
        path_changed=true
        ;;
esac

[ ! -d "$bin" ] || fail "$bin is a directory."
if ! cmp -s "$candidate" "$bin" || [ -L "$bin" ] || [ ! -x "$bin" ]; then
    mv -f -- "$candidate" "$bin"
fi
if [ "$path_changed" = true ]; then
    next_shell=$("$login_shell" -ilc 'command -v turbo-bible' </dev/null 2>/dev/null | tail -n 1)
    [ "$next_shell" = "$bin" ] || fail "A new $login_shell session did not resolve $bin."
fi
export PATH="$bin_dir:$PATH"
hash -r
[ "$(command -v turbo-bible)" = "$bin" ] && [ "$(turbo-bible --version)" = "$version" ] ||
    fail 'The installed executable did not take precedence on PATH.'
printf '%s installed at %s with all six Chinese editions.\n' "$version" "$bin"
[ "$path_changed" = false ] || printf 'Open a new terminal to pick up the PATH change.\n'
