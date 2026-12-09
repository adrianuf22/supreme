<h1 align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/wordmark-light.png">
    <img alt="Supreme" src="assets/wordmark-dark.png" width="420">
  </picture>
</h1>

My own text editor: small, fast to start, and keyboard-driven. Written in Rust
with [egui/eframe](https://github.com/emilk/egui). Runs on Linux and Windows,
with a `subl`-style launcher for WSL.

> **Status:** `0.1.0-beta.2`, the second MVP beta. Expect rough edges.

## Features

- **Folder sidebar:** show one or more folders, folders listed first, `.git` hidden. Right-click a file or folder for New File, New Folder, Delete, Refresh Folder and Find in Folder; right-click a top folder to remove it from the sidebar.
- **Tabs:** open files in tabs. Opening a file that's already open switches to its tab.
- **Editing:** monospace editor with line numbers and no line wrapping. Ctrl+= and Ctrl+- change the font size (remembered).
- **Find and replace:** Ctrl+F finds, Ctrl+Shift+F finds and replaces, in the current tab. Case-sensitive and regex toggles, every match outlined, "3 of 12", Find Next/Previous, Find All (a cursor at every match), Replace Next and Replace All. In regex mode the replacement can use `$1` or `${name}`.
- **Find in Folder:** right-click a folder to search every text file under it; click a result to open the file at the match.
- **Multiple cursors:** Ctrl+D selects the word under the cursor, then each next occurrence; Ctrl+Alt+Up/Down add a cursor on the line above or below. Typing, deleting, pasting, copying and arrow keys act on all of them. Esc or a click goes back to one cursor.
- **Saving:** Save and Save As. Unsaved tabs show a `•` (and the window title a `●`), which clears if you undo back to the saved text.
- **No lost work:** asks before closing a tab or quitting with unsaved changes.
- **Syntax highlighting:** 194 languages (Sublime Text's grammar format, via syntect), plus your own grammars. The default theme is "Supreme Night", from the logo's colours; about 30 others are built in.
- **Knows the language without a file name:** a pasted or untitled buffer gets its language from the first line (`<?php`, `#!/usr/bin/env node`) or, once you pause typing, from what the text looks like (PHP, JavaScript, TypeScript, Python, Rust, Go, Java, C#, C, C++, Ruby, Lua, HTML, XML, CSS, JSON, YAML, TOML, SQL, shell, Markdown, Dockerfile). When it isn't sure it stays Plain Text.
- **Command palette** (Ctrl+Shift+P): fuzzy search over every command. Type `set syntax php` (or just `php`) to force a language, like Sublime. A language you set is remembered for that file.
- **Make it yours:** colours, which language a file opens as, and the guessing rules are plain TOML files that apply as soon as you save them. See [Customising](#customising).
- **Status bar:** file path, save and error messages, cursor line and column, and the language with how it was chosen (`PHP · file name`, `Python · guessed`, `Markdown · set by you`). Click the language to change it.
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
| Ctrl+F | Find |
| Ctrl+Shift+F | Find and replace |
| F3 / Shift+F3 | Find next / previous |
| Ctrl+D | Select the word, then add the next occurrence |
| Ctrl+Alt+Up / Ctrl+Alt+Down | Add a cursor above / below |
| Esc | Back to one cursor; closes the find bar |
| Ctrl+= / Ctrl+- / Ctrl+0 | Font size bigger / smaller / default |
| Ctrl+Shift+P | Command palette (Ctrl+P opens it too, until there is a "go to file") |
| Ctrl+Alt+Shift+P | Show the scope names under the cursor (for writing theme rules) |

In the palette: type to filter, ↑/↓ to choose, Enter to run, Esc to close.

In the find bar: Enter finds the next match, Shift+Enter the previous, Alt+Enter
puts a cursor on every match; Tab moves to the replace field, where Enter
replaces the current match and moves on.

## Customising

Everything lives in one folder:

- Windows: `%APPDATA%\supreme`
- Linux: `~/.config/supreme` (or `$XDG_CONFIG_HOME/supreme`)
- Anywhere: set `SUPREME_CONFIG` to a folder

Open it with **Preferences → Open Config Folder**. Each file is created from a
commented template the first time you open it from the Preferences menu or the
palette. Save a file and Supreme reloads it; a mistake is reported in the
status bar (click it for the list) and the rest still applies.

| File | What it sets |
|------|--------------|
| `theme.toml` | `base` theme, `[editor]` colours (background, caret, selection, line numbers), `[scopes]` colours for any syntax scope |
| `languages.toml` | `[extensions]` (`h = "C++"`) and `[files]` patterns (`"Jenkinsfile" = "Groovy"`) that beat the built-in choice |
| `detect.toml` | Your own rules for guessing a language from text; can add to, replace or turn off the built-in ones |
| `syntaxes/` | Extra `.sublime-syntax` grammars, e.g. copied from a Sublime package |
| `state.toml` | Written by Supreme: the languages you set by hand, per file |

A `theme.toml` example:

```toml
base = "Supreme Night"     # or "Dracula", "Nord", "Monokai Extended", "Blackboard.tmTheme" (a file in this folder)

[editor]
caret = "#FFD27A"

[scopes]
"comment"            = { fg = "#7D80A0", italic = true }
"string"             = "#8EF0C8"
"source.php keyword" = "#FF8A8A"
```

A rule for `string` recolours every kind of string, beating the base theme's
more specific rules. To find a scope name, put the cursor on the text and press
Ctrl+Alt+Shift+P. **Theme: …** in the palette switches `base` for you.

The language is chosen in this order: set by you → `languages.toml` → file
name → first line → guessed from the text → Plain Text.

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
- No session restore yet. Find in Folder can't replace.
- Delete in the sidebar deletes for good; nothing goes to the Recycle Bin or Trash.
- Find in Folder reads the files on disk, so unsaved changes aren't searched. It skips `.git`, binary files and files over 4 MB, and stops at 10,000 matches.
- With several cursors, undo (Ctrl+Z) goes back to one cursor first.
- Very large files (several MB) get slow to edit; files over 2 MB are shown without colours.
- Bold in themes isn't shown: the editor font has no bold style. Background colours of individual scopes aren't shown either.
- Themes in Sublime's newer `.sublime-color-scheme` format can't be used as a base; `.tmTheme` files can.
- Guessing needs at least 3 non-empty lines and only reads the first 20 KB.
- Opening WSL files from the Windows build goes through `\\wsl.localhost`, which is slower for big folders.

## License

[MIT](LICENSE)

## Credits

- Rafael Reis ([@reisraff](https://reisraff.github.io/))
