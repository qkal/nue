# AGENTS.md

Guidance for AI agents working in this repository.

## Project status

`nue` is a Tauri 2 desktop flashcard app with a Rust workspace and React frontend.

| Area | Path |
|------|------|
| Domain / scheduler / renderer | `crates/anki_core` |
| SQLite storage | `crates/storage` |
| Anki compatibility stubs | `crates/anki_compat` |
| Desktop app | `apps/desktop` |
| Design spec | `docs/superpowers/specs/2026-06-06-anki-compatible-core-design.md` |
| Implementation plan | `docs/superpowers/plans/2026-06-06-v1-implementation-plan.md` |

## Cursor Cloud specific instructions

### Update script

```bash
cd apps/desktop && npm install
```

Rust dependencies are fetched by Cargo on first build. On Linux, system packages for Tauri are required (see README).

### Services

| Service | Required? | How to run |
|---------|-----------|------------|
| nue desktop (dev) | For UI work | `cd apps/desktop && npm run tauri dev` |

No background server; the app is a local desktop process with SQLite.

### Lint / test / build

```bash
# Rust unit + integration tests (library crates)
cargo test -p anki_core -p storage -p anki_compat

# Frontend production build
cd apps/desktop && npm run build

# Desktop binary (debug)
cargo build --manifest-path apps/desktop/src-tauri/Cargo.toml
```

### Git

- Default branch: `main`
- Remote: `origin` → `https://github.com/qkal/nue`

### Gotchas

- UI must not implement scheduler or template logic; use Tauri commands in `apps/desktop/src-tauri/src/commands.rs`.
- Do not copy Anki source into `anki_compat` without updating `ATTRIBUTION.md` and license files first.
- Tauri Linux builds need GTK/WebKit dev libraries installed in the VM.
- `cargo test` at workspace root builds the desktop crate too; use `-p` flags for faster library-only runs.
