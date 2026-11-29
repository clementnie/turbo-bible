# Turbo Bible CJK Enhanced

This is an independently maintained build of [Turbo Bible](https://github.com/mathiasror/turbo-bible) by Mathias Rør. It makes the completed CJK improvements available while upstream review proceeds. Turbo Bible retains its upstream authorship, notices, and MIT OR Apache-2.0 license.

## Install or update

The prebuilt packages target x86_64 and ARM64 Linux with glibc 2.35 or newer, including compatible Orange Pi Zero 2W installations. ARM32 and musl systems are outside the prebuilt packages' supported platforms.

```sh
curl -fsSL https://raw.githubusercontent.com/clementnie/turbo-bible/cjk-enhanced/install.sh | sh
```

Run the same command to update. The installer verifies the archive, installs the reader into `~/.local/bin`, and invokes the separate [Chinese translation pack](https://github.com/clementnie/turbo-bible-chinese). The two Chinese New Version editions come directly from eBible. Existing installations of the editions are reused. Internet access is needed to obtain missing release and pack files. A new terminal may be needed after installation.

## Read

```sh
turbo-bible
turbo-bible --language zh-CN --translation zh-cuvs
turbo-bible --language zh-TW --translation zh-cuvt
```

Fresh installations open in English with KJV. Existing preferences are preserved. The interface and edition flags are independent session choices. Set `interface_language` in `~/.config/turbo-bible/config.toml` for a persistent choice. All six Chinese editions from the pack are optional.

Use a UTF-8 locale and a terminal font with CJK glyphs. Reading works without X11 or Wayland. Clipboard operations depend on the available terminal or graphical clipboard integration. A physical terminal's glyph coverage and display-width behavior depend on its firmware and font.

## Build locally

With the complete development checkout and the translation pack as sibling projects, run `sh install.sh` from the core checkout. This uses Cargo and the upstream data recipes. Run `sh install.sh --offline` when the required crates, pinned build data, and translation data are already cached.
