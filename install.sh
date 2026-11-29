#!/bin/sh
# SPDX-License-Identifier: MIT OR Apache-2.0
# Keep the entry point in one parsed block for curl | sh.
{
set -eu
if [ -f "$(dirname "$0")/scripts/install-source.sh" ] &&
   [ -f "$(dirname "$0")/Cargo.toml" ] && [ "${0##*/}" = install.sh ]; then
    exec sh "$(dirname "$0")/scripts/install-source.sh" "$@"
fi

fail() { printf 'Turbo Bible: %s\n' "$*" >&2; exit 1; }
fetch() { curl --proto '=https' --proto-redir '=https' --retry 2 -fsSL "$@"; }
[ "$#" -eq 0 ] || fail 'The release installer takes no arguments.'
[ "$(uname -s)" = Linux ] || fail 'Prebuilt packages require Linux.'
case "$(uname -m)" in
    x86_64|amd64) arch=x86_64 ;;
    aarch64|arm64) arch=aarch64 ;;
    *) fail "Unsupported CPU architecture $(uname -m). Use x86_64 or ARM64 Linux." ;;
esac
[ "$(id -u)" -ne 0 ] || fail 'Run as your regular user.'
case "${HOME:-}" in /*) ;; *) fail 'An absolute HOME is required.' ;; esac
for utility in curl sha256sum tar; do
    command -v "$utility" >/dev/null 2>&1 || fail "Missing system utility $utility."
done
repo=https://github.com/clementnie/turbo-bible
tag_url=$(fetch -o /dev/null -w '%{url_effective}' "$repo/releases/latest")
case "$tag_url" in "$repo/releases/tag/"*) ;; *) fail 'Could not resolve the CJK release.' ;; esac
tag=${tag_url##*/}
printf '%s\n' "$tag" | grep -Eq '^v[0-9]+\.[0-9]+\.[0-9]+-cjk\.[0-9]+$' ||
    fail 'The fork latest release is outside the CJK distribution channel.'

bin_dir=$HOME/.local/bin
mkdir -p "$bin_dir"
stage=$(mktemp -d "$bin_dir/.turbo-bible.XXXXXXXX")
trap 'rm -rf "$stage"' 0
trap 'exit 129' HUP
trap 'exit 130' INT
trap 'exit 143' TERM
target=$bin_dir/turbo-bible
archive=turbo-bible-linux-$arch.tar.gz
expected="turbo-bible ${tag#v}"
if [ ! -x "$target" ] || [ "$("$target" --version 2>/dev/null || :)" != "$expected" ]; then
    base=$repo/releases/download/$tag
    fetch -o "$stage/SHA256SUMS" "$base/SHA256SUMS"
    fetch -o "$stage/$archive" "$base/$archive"
    checksum=$(awk -v archive="$archive" '$2 == archive && NF == 2 {print $1}' "$stage/SHA256SUMS")
    [ "${#checksum}" -eq 64 ] || fail "Missing or ambiguous SHA-256 for $archive."
    actual=$(sha256sum < "$stage/$archive")
    [ "${actual%% *}" = "$checksum" ] || fail "SHA-256 mismatch for $archive."
    tar -xOzf "$stage/$archive" turbo-bible > "$stage/turbo-bible"
    chmod 755 "$stage/turbo-bible"
    [ "$("$stage/turbo-bible" --version)" = "$expected" ] ||
        fail 'The downloaded executable did not report the expected version.'
    "$stage/turbo-bible" install --translations-dir "$stage/verify" ||
        fail 'Could not extract the embedded KJV.'
    [ -s "$stage/verify/en-kjv.db" ] || fail 'The embedded KJV is missing.'
    [ ! -d "$target" ] || fail "$target is a directory."
    mv -f "$stage/turbo-bible" "$target"
fi
[ "$("$target" --version)" = "$expected" ] || fail 'Installed version check failed.'
printf '%s installed at %s\n' "$expected" "$target"

add_path() {
    grep -Fqx '# Turbo Bible user-local PATH' "$1" 2>/dev/null && return
    cat >> "$1" <<'PATH_SETUP'

# Turbo Bible user-local PATH
case "$PATH" in
    "$HOME/.local/bin"|"$HOME/.local/bin:"*) ;;
    *) export PATH="$HOME/.local/bin:$PATH" ;;
esac
PATH_SETUP
}
if [ "$(command -v turbo-bible || :)" != "$target" ]; then
    login_shell=${SHELL:-/bin/sh}
    case "${login_shell##*/}" in
        bash)
            login=$HOME/.profile
            for profile in "$HOME/.bash_profile" "$HOME/.bash_login"; do
                if [ -r "$profile" ]; then login=$profile; break; fi
            done
            add_path "$HOME/.bashrc"
            add_path "$login"
            ;;
        zsh) add_path "${ZDOTDIR:-"$HOME"}/.zshrc" ;;
        sh|dash|ksh) add_path "$HOME/.profile" ;;
        *) printf 'Add %s to the front of your shell PATH.\n' "$bin_dir" ;;
    esac
    printf 'Open a new terminal to pick up PATH changes.\n'
fi
export PATH="$bin_dir:$PATH"
hash -r
[ "$(command -v turbo-bible)" = "$target" ] || fail 'Installed binary did not resolve on PATH.'

translations=${XDG_DATA_HOME:-"$HOME/.local/share"}/turbo-bible/translations
all_chinese_installed() {
    for code in zh-cuvs zh-cuvt zh-occbs zh-occbt zh-cnvs zh-cnvt; do
        [ -r "$translations/$code.db" ] &&
            [ "$(dd if="$translations/$code.db" bs=15 count=1 2>/dev/null)" = 'SQLite format 3' ] ||
            return 1
    done
}
if ! all_chinese_installed; then
    pack=6d6b2cfcd0b6be7025f342c7b27bdf9c5b19768c # v1.0.0
    mkdir "$stage/pack"
    if ! fetch -o "$stage/pack.tar.gz" "https://codeload.github.com/clementnie/turbo-bible-chinese/tar.gz/$pack" ||
       ! tar -xzf "$stage/pack.tar.gz" -C "$stage/pack" ||
       ! sh "$stage/pack/turbo-bible-chinese-$pack/install.sh" --all ||
       ! all_chinese_installed; then
        fail 'Core application installed. Chinese pack installation is incomplete. Rerun to retry.'
    fi
fi
printf 'All six Chinese editions are available.\n'
}
