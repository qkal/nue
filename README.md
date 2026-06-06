# nue

Windows-first desktop flashcard app with Anki-compatible core (scheduler v3, templates, local decks). Built with Tauri, Rust, and React.

## Requirements

- Rust 1.85+ (see `rust-toolchain.toml`)
- Node.js 20+
- Linux: WebKit/GTK dev packages (`libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev`, `patchelf`)

## Project layout

```text
crates/anki_core   — domain model, scheduler v3, template renderer
crates/storage    — SQLite persistence and app data paths
crates/anki_compat — compatibility fixtures (future Anki porting)
apps/desktop      — Tauri 2 + React UI
```

## Development

```bash
# Install frontend deps
cd apps/desktop && npm install

# Run desktop app (dev)
npm run tauri dev

# Or from repo root
cargo test
cd apps/desktop && npm run build
cargo build --manifest-path apps/desktop/src-tauri/Cargo.toml
```

## Data location

- Windows: `%APPDATA%\nue\`
- Linux: `~/.local/share/nue/`

Contains `collection.sqlite`, `media/`, and `backups/`.

## License

AGPL-3.0-or-later. See `LICENSE`, `NOTICE`, and `ATTRIBUTION.md`.
