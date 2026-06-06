# Anki-Compatible Flashcard App Design

Date: 2026-06-06

## Goal

Build `nue`, a Windows-first desktop flashcard repetition app with Linux support, using Tauri, Rust, and TypeScript where useful. The first product version focuses on an Anki-compatible core: Anki v3-style scheduling without FSRS, Anki-like card rendering, full note type/template flexibility, and local deck creation inside the app. Import/export from `.apkg` is out of scope for v1, but the internal model must be designed so future Anki import/export maps naturally onto it.

The project may directly port or adapt portions of Anki. Anki is licensed under the GNU Affero General Public License version 3 or later, with some portions under other licenses. This project will use an AGPL/GPL-compatible open source path, keep attribution and license notices, and clearly mark modules that are ported or derived from Anki.

## Chosen Approach

Use a Rust-first Anki-derived core behind a Tauri desktop UI.

```text
Tauri UI
   |
   v
Rust commands
   |
   v
anki_core
|-- scheduler v3
|-- note/card model
|-- template renderer
|-- media resolver
`-- SQLite-backed storage
```

This keeps the compatibility-sensitive behavior in testable Rust crates while allowing the TypeScript UI to stay focused on interaction and presentation.

Rejected alternatives:

- Embedding Anki's Python runtime as a sidecar would reduce scheduler risk, but it would make Windows packaging and runtime boundaries harder.
- Building an Anki-like app first and adding compatibility later would be faster initially, but risks incompatible storage and scheduler assumptions.

## Architecture

```text
nue
|-- apps/desktop
|   |-- Tauri shell
|   |-- TypeScript UI
|   `-- Rust Tauri commands
|-- crates/anki_core
|   |-- domain model
|   |-- scheduler v3
|   |-- template rendering
|   |-- media resolution
|   `-- compatibility tests
|-- crates/storage
|   |-- SQLite repositories
|   |-- migrations
|   `-- app data paths
`-- crates/anki_compat
    |-- ported Anki-derived logic
    |-- attribution notes
    `-- future import/export helpers
```

Runtime boundaries:

```text
+-------------------------------+
| TypeScript UI                 |
| Decks, browser, editor, review|
+---------------+---------------+
                | Tauri commands
+---------------v---------------+
| Rust application services     |
| use cases, validation, DTOs   |
+---------------+---------------+
                | calls
+---------------v---------------+
| anki_core                     |
| scheduler, renderer, entities |
+---------------+---------------+
                | repository traits
+---------------v---------------+
| SQLite + media directory      |
| Windows app data first        |
+-------------------------------+
```

The UI must not own scheduler rules, card generation, or template semantics. It calls Rust commands and renders returned DTOs.

## Data Model

The database uses an app-owned SQLite schema that preserves Anki's core concepts.

```text
Deck
|-- id
|-- name
|-- parent_id
|-- options_id
`-- counts cache

DeckOptions
|-- new_per_day
|-- reviews_per_day
|-- learning_steps
|-- relearning_steps
|-- graduating_interval
|-- easy_interval
|-- starting_ease
|-- hard_interval_factor
|-- easy_bonus
`-- bury_siblings

NoteType
|-- id
|-- name
|-- fields[]
|-- templates[]
`-- css

Note
|-- id
|-- note_type_id
|-- deck_id
|-- field_values
|-- tags
`-- created/updated

Card
|-- id
|-- note_id
|-- template_id
|-- deck_id
|-- queue/state
|-- due
|-- interval
|-- ease_factor
|-- reps
|-- lapses
`-- last_reviewed_at
```

Relationships:

```text
DeckOptions 1 -- * Deck
Deck        1 -- * Note
NoteType    1 -- * Note
Note        1 -- * Card
Template    1 -- * Card
Card        1 -- * ReviewLog
```

`NoteType` supports arbitrary fields, arbitrary templates, and custom CSS from v1. The app can provide Basic, Basic Reversed, and Cloze presets, but those presets do not limit the underlying model.

## Scheduler

The first scheduler is Anki v3-style without FSRS. FSRS remains a future scheduling strategy.

Card states:

```text
New
Learning
Review
Relearning
```

Review flow:

```text
Due queue
   |
   v
Render question
   |
   v
Reveal answer
   |
   v
Apply Again / Hard / Good / Easy
   |
   v
Update card state + ReviewLog
   |
   v
Next due card
```

V1 scheduler scope:

- new, learning, review, and relearning queues
- daily deck limits
- learning and relearning steps
- Again, Hard, Good, and Easy ratings
- ease factor, intervals, lapses, and repetitions
- sibling burying as a deck option
- review logs for auditability and future statistics
- behavior tests for representative scheduler transitions

## Rendering

Rendering is handled by Rust and returned to the UI as safe HTML plus metadata.

```text
Note fields + Template + CSS
          |
          v
Template renderer
          |
          v
RenderedCard
|-- question_html
|-- answer_html
|-- css
`-- media_refs
```

V1 renderer scope:

- field replacement such as `{{Front}}`, `{{Back}}`, and custom field names
- front and back templates
- note type CSS
- local media references resolved through a media resolver
- Cloze template support
- sanitization and Tauri-safe asset loading

## Desktop UI

The UI is Anki-like and includes the main learning workflows.

```text
Desktop UI
|-- Deck panel
|-- Add note
|-- Card browser
|-- Note type editor
|-- Deck options
`-- Review screen
```

Deck panel:

```text
[Deck Panel]
Deck name        New  Learn  Due
---------------------------------
Spanish          12   3      28
Rust             5    0      10

Actions: Add Deck | Add Note | Browse | Options | Study
```

Review screen:

```text
[Review Screen]
+-------------------------------+
| Question HTML                 |
| media rendered inline         |
+-------------------------------+
| Show Answer                   |
+-------------------------------+

After reveal:
Again | Hard | Good | Easy
```

Note type editor:

```text
[Note Type Editor]
Fields: Front, Back, Example, Audio
Templates:
  Card 1
    Front Template
    Back Template
    CSS
Preview
```

Primary v1 flow:

```text
Create deck
   |
Create or edit note type
   |
Add note
   |
Generate cards from templates
   |
Study deck
   |
ReviewLog saved
```

The card browser filters by deck, note type, tags, and card state. Deck options expose scheduler settings. FSRS controls are not shown in v1.

## Storage

V1 storage is local-only.

```text
Windows App Data
`-- nue
    |-- collection.sqlite
    |-- media
    |   |-- sha1-or-id.ext
    |   `-- ...
    `-- backups
```

Linux uses the corresponding user application data directory. SQLite migrations version the schema. Media files live outside the database with stable references from records.

## Licensing and Attribution

Because this project may port Anki code directly, it must:

- use an AGPL/GPL-compatible open source license;
- preserve required upstream Anki notices;
- include `NOTICE` or `ATTRIBUTION` documentation;
- mark ported or derived modules explicitly;
- record source commit references when porting behavior from Anki;
- keep third-party license exceptions visible when copied code requires them.

The implementation plan must include an early licensing task before copying or porting Anki source files.

## Testing Strategy

Automated tests:

- scheduler unit tests for state transitions and interval/ease calculations
- renderer unit tests for fields, CSS, cloze, and media references
- storage integration tests for migrations, repositories, and review flow persistence
- application service tests for create deck, create note type, add note, and review card

Manual/UI validation:

- create a deck
- create or edit a note type
- add a note
- review a generated card
- confirm review state changes in the UI

Future compatibility fixtures:

- import known Anki decks
- compare scheduler and rendering behavior against upstream Anki for selected scenarios

## V1 Non-Goals

- `.apkg` import/export
- AnkiWeb sync or accounts
- FSRS scheduling
- mobile apps
- advanced statistics beyond basic review logs
- full parity with every Anki template edge case

## Implementation Defaults

- License the repository under AGPL-3.0-or-later unless a later legal review requires a stricter compatible license.
- Use React, Vite, and TypeScript for the Tauri UI.
- Use `rusqlite` for SQLite access and embedded SQL migrations owned by the storage crate.
- Store scheduler compatibility fixtures as JSON so they can be loaded through Rust `serde` tests and reused by future import/export tests.
- Start `crates/anki_compat` with behavior notes, source references, and tests. Copy or port upstream Anki source only after the licensing and attribution files exist.
