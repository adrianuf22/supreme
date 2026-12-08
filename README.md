<h1 align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/wordmark-light.png">
    <img alt="Supreme" src="assets/wordmark-dark.png" width="420">
  </picture>
</h1>

My own text editor: small, fast to start, and keyboard-driven. Written in Rust
with [egui/eframe](https://github.com/emilk/egui). Runs on Linux and Windows,
with a `subl`-style launcher for WSL.

> **Status:** `0.1.0-beta.1`, the first MVP beta. Expect rough edges.

## Features

- **Folder sidebar:** show one or more folders, folders listed first, `.git` hidden. Refresh with ⟳; right-click a folder to remove it.
- **Tabs:** open files in tabs. Opening a file that's already open switches to its tab.
- **Editing:** monospace editor with line numbers and no line wrapping.
- **Saving:** Save and Save As. Unsaved tabs show a `•` (and the window title a `●`), which clears if you undo back to the saved text.
- **No lost work:** asks before closing a tab or quitting with unsaved changes.
- **Syntax highlighting:** 194 languages (Sublime Text's grammar format, via syntect). The language comes from the file name, or from the first line when that doesn't decide it (`<?php`, `#!/usr/bin/env node`), so even an unsaved buffer gets colours as you type. The default theme is "Supreme Night", from the logo's colours.
- **Status bar:** file path, save and error messages, cursor line and column, and the language with how it was chosen (`PHP · file name`, `JavaScript · first line`).
- **One window:** `sup -a PATH` sends files and folders to the window that's already open.

## Install

### Windows, launched from WSL (recommended)

```bash
scripts/install-wsl.sh
```

This script:

1. cross-compiles `supreme.exe` (see [Building for Windows](#building-for-windows)),
2. installs it to `%LOCALAPPDATA%\Programs\Supreme\supreme.exe`,
3. links the `sup` launcher into `~/.local/bin`.

Re-run it to update; close Supreme first, because Windows can't replace a running exe.

### Linux

```bash
cargo build --release
cp target/release/supreme ~/.local/bin/sup
```

## Usage

```bash
sup                     # new window
sup .                   # new window showing this folder
sup src/main.rs         # open a file (its folder shows in the sidebar)
sup notes/todo.md       # a file that doesn't exist yet opens empty; saving creates it
sup -a ../other-repo    # add to the running window (opens one if none is running)
sup -a README.md
```

The WSL launcher turns paths into Windows paths (`\\wsl.localhost\…`) and
starts the editor in the background, so the shell stays free. Set
`SUPREME_EXE` to run a different binary; a Linux binary gets Linux paths.

### Shortcuts

| Keys | Action |
|------|--------|
| Ctrl+N | New file |
| Ctrl+O | Add folder |
| Ctrl+S | Save |
| Ctrl+Shift+S | Save as |
| Ctrl+W | Close tab (or middle-click the tab) |
| Ctrl+PageDown / Ctrl+PageUp | Next / previous tab |
| Ctrl+Q | Quit |

## Development

Requires Rust 1.81 or newer. There are no system build dependencies (no GTK).

```bash
cargo run -- .      # run the Linux build (under WSLg on WSL)
cargo test
cargo clippy
```

### Building for Windows

```bash
scripts/build-windows.sh   # → target/x86_64-pc-windows-gnu/release/supreme.exe
```

This cross-compiles with [cargo-zigbuild](https://github.com/rust-cross/cargo-zigbuild),
with zig installed from pip into `.local-venv`, so it needs no `sudo` and no mingw.
The script installs anything missing on its first run.

### Logo and icons

`assets/` holds the logo: `icon.png` (the 1024 px app icon), `mark.png` (the bubble alone)
and the two wordmarks. After changing `icon.png`, run `scripts/make-icons.sh` to regenerate
the window icon (`icon-256.png`) and the Windows exe icon (`assets/windows/`).

### How `-a` works

The open window listens on `127.0.0.1` on a random port. It writes the port
and a random token to a per-user file (`%TEMP%` on Windows, `$XDG_RUNTIME_DIR`
on Linux). `sup -a` reads that file, sends the token and paths, and exits.
If no window answers, it opens a new one.

## Known limits

- UTF-8 text files only; other files refuse to open.
- Add Folder and Save As take a typed path (`~` works). There is no native file dialog yet.
- No search or session restore yet. You can't yet pick the language by hand or change the colours (a command palette and theme files are planned).
- Very large files (several MB) get slow to edit; files over 2 MB are shown without colours.
- Bold in themes isn't shown: the editor font has no bold style.
- Opening WSL files from the Windows build goes through `\\wsl.localhost`, which is slower for big folders.

## License

[MIT](LICENSE)

## Credits

- Rafael Reis ([@reisraff](https://reisraff.github.io/))
