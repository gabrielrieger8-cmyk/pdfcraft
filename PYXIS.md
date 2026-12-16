# pyxis fork

This fork exists only to build the **web (wasm) app** that the pyxis-ai hub embeds, from an
upstream **release tag** plus a small stack of pyxis commits. It lives at
github.com/gabrielrieger8-cmyk/pdfcraft; upstream is github.com/storytold/pdfcraft (fetch-only).

## Branch model

- `main`: `<upstream release tag>` + pyxis commits, always rebased (never merged):
  1. this file;
  2. `craft-web-host` from the pyxis fork of craft-libs (`[patch."https://github.com/storytold/craft-libs"]`
     in the root `Cargo.toml`), which adds `&hostOrigin=`: pyxis frames the app in a sandboxed
     (opaque-origin) iframe on another origin and names its own origin in the URL;
  3. app-specific fixes, one commit each, when the app itself refuses that setup.
- `pyxis-v<x.y.z>`: the stack as rebased onto upstream `v<x.y.z>`, kept as history.
- Tags `v<x.y.z>-pyxis.<n>`: a build, with its release
  `pdfcraft-web-<x.y.z>-pyxis.<n>.zip` + `.sha256`.

## Build and upstream bump

Both run from the pyxis-ai repo:

- `scripts/craft-build.sh pdfcraft` builds the current `main` like upstream's release `web` job
  (stable Rust + wasm32-unknown-unknown, trunk 0.21.14, `packaging/web/package.sh`), tags it,
  publishes the release and re-pins pyxis;
- `scripts/craft-sync-upstream.sh pdfcraft v<x.y.z>` rebases this stack onto a new upstream release
  and then builds it.

## The desktop commits (`gr08: …`)

Since 2026-11-18 the stack also carries, after the pyxis commits, the commits of a local
desktop build: the Wayland wheel fix (winit vendored in `vendor/winit-wheel`), the macOS style interface
and the translucent top (the tab strip). Every one of them is a preference that is off by default on
the desktop; on `wasm32` the macOS style is on by default (the sandboxed frame has no storage, so a
saved preference never reaches the web build) and the window's close button is not drawn.

The same branch therefore gives two things: the web build pyxis embeds, and the AppImage of the
local desktop build (`packaging/linux/package.sh --formats appimage`). The official updater is off
for that build: `craft update` refuses, and
`~/.local/share/ArtCraft/versions/versions.json` pins the app so it offers no update itself.

A new upstream release: `scripts/craft-sync-upstream.sh pdfcraft v<x.y.z>` rebases the whole stack,
these commits included (resolve, run the tests with `XDG_DATA_HOME` pointed at an empty folder, as
the pins file fails an upstream updater test otherwise); then build the AppImage from the new
`main`, install it and set the app's `Pinned` version in `versions.json`.
