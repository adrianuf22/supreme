# Supreme

A personal text editor in Rust on **egui/eframe 0.31**. One window: a folder
sidebar (several folders), tabbed editor, status bar. Version `0.1.0-beta.1`.

## Layout

| File | Role |
|------|------|
| `src/main.rs` | CLI parsing (`[-a] [PATH...]`), single-instance handoff, eframe launch |
| `src/app.rs` | `Supreme` app state and all UI: menu, sidebar, tabs, editor, status bar, modal dialogs |
| `src/document.rs` | `Document`: one buffer (path, text, saved hash, cursor line/col) |
| `src/highlight.rs` | `Syntaxes` (syntect + two-face grammars, the Supreme Night theme, language detection by file name then first line) and `Cache` (per-line highlighting state) |
| `src/tree.rs` | `Node`: lazily read folder tree (dirs first, `.git` hidden) |
| `src/ipc.rs` | `-a` support: running window listens on 127.0.0.1, port + token in a per-user file |
| `scripts/build-windows.sh` | Cross-compiles `supreme.exe` from WSL via `cargo-zigbuild` |
| `scripts/install-wsl.sh` | Builds and installs the exe, links the launcher to `~/.local/bin/sup` |
| `build.rs` | Links `assets/windows/supreme.res` (the exe icon) into Windows builds |
| `assets/` | Logo: `icon.png` (1024 px app icon), `mark.png`, `wordmark-{light,dark}.png`; `icon-256.png` is embedded as the window icon |
| `scripts/make-icons.sh` | Regenerates `icon-256.png`, `windows/supreme.ico` and `windows/supreme.res` from `icon.png` (Pillow + `zig rc`) |
| `scripts/sup` | WSL launcher (`sup`), like `subl`: converts paths with `wslpath -w`, starts the exe detached |

## How the app works

- **Highlighting:** each `Document` has a `language` (with its `Source`) and a `highlight::Cache`. The editor's layouter calls `Cache::update` with an 8 ms budget per frame, then `Cache::layout`. `update` keeps unchanged lines at the top and bottom, re-highlights from the first changed line, and stops once a line starts in the same parser state as before. The invariant, tested in `incremental_matches_fresh_after_edits`: after any edit the cache equals a fresh highlight. Timing (release, 10,000 lines): about 1.3 ms per keystroke, 287 ms for a full first pass (spread over frames), 3 ms to build the layout. Run it with `cargo test --release -- --ignored --nocapture timing`.
- Languages are chosen when a tab opens, after Save As, and whenever the first line changes in a buffer whose file name didn't decide it.
- Text shown in egui's proportional font (tabs, menus) must use glyphs Ubuntu-Light has: `•` works, `●` shows as a box on Windows.

- UI code never mutates state while drawing: it pushes `Action`s, applied after the panels in `update()`. Follow that pattern for new UI.
- Modals live in `Dialog`. They refer to documents by `doc_id`, not tab index, because indexes shift when tabs close.
- "Unsaved" compares a hash of the text with the hash at the last save, so undoing back to the saved text clears it.
- The editor layouter turns off wrapping, so the line-number gutter (a label next to the `TextEdit`) stays in line with the text. Keep gutter and editor on the same `FontId`.
- `-a` paths arrive on an `mpsc` channel that `update()` drains every frame.
- `Supreme::open_paths`: folders join the sidebar, files open in tabs, and a missing file whose folder exists opens as a new empty buffer.

## Toolchain constraints

- The local Rust is **1.84** and `rust-version = "1.81"`. `.cargo/config.toml` makes the resolver choose versions that work with that Rust. Don't bump eframe past 0.31, which is the last release supporting Rust < 1.85, without upgrading Rust.
- Clippy enforces the minimum Rust version: avoid newer std APIs (for example, use `map_or(true, …)`, not `is_none_or`).
- The Windows build is `x86_64-pc-windows-gnu`, linked by zig from pip (`ziglang` in `.local-venv`). `cargo-zigbuild` is pinned to 0.20.1 (newer needs Rust 1.88). A shim gives Rust zig's `dlltool`. There is no sudo, so no mingw/GTK.
- Release builds on Windows use the GUI subsystem, so no console window opens.
- The exe icon is a prebuilt `.res` committed in `assets/windows/`, so builds need no resource compiler; regenerate it with `scripts/make-icons.sh`, never edit it by hand.
- The logo was designed by dot (ChatGPT) through llm-relay, thread `supreme-logo` (messages 275-284): a yellow "?!" speech bubble on navy #292A3D, "!" drawn as a text cursor.

## Commands

```bash
cargo run -- .                  # Linux build (WSLg)
cargo test                      # unit tests in document.rs, tree.rs, app.rs
cargo clippy                    # must stay warning-free
scripts/build-windows.sh        # → target/x86_64-pc-windows-gnu/release/supreme.exe
scripts/install-wsl.sh          # build + install exe + link launcher
```

## Verifying UI changes

- Linux: `WAYLAND_DISPLAY= ./target/debug/supreme <path> &` then `import -window "<title>" shot.png`. The window title is `<file> — Sup?!`.
- Windows: there is no xdotool. Capture only the Supreme window's rectangle with PowerShell (`GetWindowRect` + `CopyFromScreen`), never the full screen.
- Typing and saving can't be automated here. Say so instead of claiming they were tested.

## Conventions

- Commit messages: short imperative summary line.
- Default branch `master`; commits are GPG-signed, never bypass signing.
- Keep the README's Features, Shortcuts and Known limits sections up to date when behavior changes.
