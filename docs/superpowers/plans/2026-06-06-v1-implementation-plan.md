# V1 Implementation Plan

Date: 2026-06-06

Based on: `docs/superpowers/specs/2026-06-06-anki-compatible-core-design.md`

## Milestones

### M1 — Repository scaffold
- AGPL-3.0 license, NOTICE, ATTRIBUTION files
- Rust workspace: `crates/anki_core`, `crates/storage`, `crates/anki_compat`
- `apps/desktop`: Tauri 2 + React + Vite + TypeScript
- Root README with setup instructions

### M2 — Domain & scheduler (`anki_core`)
- Entities: Deck, DeckOptions, NoteType, Note, Card, ReviewLog
- Scheduler v3 (no FSRS): New/Learning/Review/Relearning, Again/Hard/Good/Easy
- Template renderer: field replacement, cloze, CSS passthrough
- JSON scheduler fixtures + unit tests

### M3 — Storage (`storage`)
- SQLite schema + embedded migrations
- Repositories for all entities
- App data paths (Windows + Linux)
- Integration tests

### M4 — Application layer (`apps/desktop` Rust)
- Tauri commands: decks, note types, notes, cards, review
- DTOs for UI consumption
- Media directory management

### M5 — Desktop UI (TypeScript)
- Deck panel with counts
- Add deck / add note flows
- Review screen (question → answer → rating)
- Card browser (filter by deck/state)
- Note type editor (fields, templates, CSS)
- Deck options editor

### M6 — Verification
- `cargo test` all crates
- `cargo build` desktop app
- `npm run build` frontend
- Manual flow: create deck → note type → note → study

## Task order

1. Licensing files
2. Workspace Cargo.toml
3. `anki_core` domain + scheduler + renderer + tests
4. `anki_compat` attribution stub + fixture loader
5. `storage` migrations + repos + tests
6. Tauri app shell + commands
7. React UI screens
8. AGENTS.md / README update
