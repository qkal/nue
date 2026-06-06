use anki_core::{
    Card, CardState, CardTemplate, Deck, DeckCounts, DeckOptions, Note, NoteType, NoteTypeField,
    Rating, ReviewLog, Scheduler,
};
use chrono::{DateTime, Utc};
use rusqlite::{params, Connection};
use thiserror::Error;
use uuid::Uuid;

use crate::paths::AppPaths;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("sqlite: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("serde: {0}")]
    Serde(#[from] serde_json::Error),
    #[error("not found: {0}")]
    NotFound(String),
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
}

const MIGRATION_001: &str = r#"
CREATE TABLE IF NOT EXISTS decks (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    parent_id TEXT,
    options_json TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS note_types (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    fields_json TEXT NOT NULL,
    templates_json TEXT NOT NULL,
    css TEXT NOT NULL DEFAULT ''
);

CREATE TABLE IF NOT EXISTS notes (
    id TEXT PRIMARY KEY NOT NULL,
    note_type_id TEXT NOT NULL REFERENCES note_types(id),
    deck_id TEXT NOT NULL REFERENCES decks(id),
    field_values_json TEXT NOT NULL,
    tags_json TEXT NOT NULL DEFAULT '[]',
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS cards (
    id TEXT PRIMARY KEY NOT NULL,
    note_id TEXT NOT NULL REFERENCES notes(id),
    template_id TEXT NOT NULL,
    deck_id TEXT NOT NULL REFERENCES decks(id),
    state TEXT NOT NULL,
    due INTEGER NOT NULL DEFAULT 0,
    interval_days INTEGER NOT NULL DEFAULT 0,
    ease_factor REAL NOT NULL DEFAULT 2.5,
    reps INTEGER NOT NULL DEFAULT 0,
    lapses INTEGER NOT NULL DEFAULT 0,
    learning_step INTEGER NOT NULL DEFAULT 0,
    last_reviewed_at TEXT
);

CREATE TABLE IF NOT EXISTS review_logs (
    id TEXT PRIMARY KEY NOT NULL,
    card_id TEXT NOT NULL REFERENCES cards(id),
    rating INTEGER NOT NULL,
    state_before TEXT NOT NULL,
    state_after TEXT NOT NULL,
    interval_days INTEGER NOT NULL,
    ease_factor REAL NOT NULL,
    reviewed_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS schema_version (
    version INTEGER PRIMARY KEY NOT NULL
);
INSERT OR IGNORE INTO schema_version (version) VALUES (1);
"#;

pub struct Collection {
    conn: Connection,
    paths: AppPaths,
}

impl Collection {
    pub fn open(paths: &AppPaths) -> Result<Self, StorageError> {
        paths.ensure_dirs()?;
        let conn = Connection::open(&paths.database)?;
        conn.execute_batch(MIGRATION_001)?;
        Ok(Self {
            conn,
            paths: paths.clone(),
        })
    }

    pub fn open_in_memory() -> Result<Self, StorageError> {
        let conn = Connection::open_in_memory()?;
        conn.execute_batch(MIGRATION_001)?;
        Ok(Self {
            conn,
            paths: AppPaths::new(":memory:"),
        })
    }

    pub fn paths(&self) -> &AppPaths {
        &self.paths
    }

    // --- Decks ---

    pub fn create_deck(&self, name: &str, parent_id: Option<Uuid>) -> Result<Deck, StorageError> {
        let deck = Deck {
            id: Uuid::new_v4(),
            name: name.to_string(),
            parent_id,
            options: DeckOptions::default(),
        };
        self.conn.execute(
            "INSERT INTO decks (id, name, parent_id, options_json) VALUES (?1, ?2, ?3, ?4)",
            params![
                deck.id.to_string(),
                deck.name,
                deck.parent_id.map(|id| id.to_string()),
                serde_json::to_string(&deck.options)?,
            ],
        )?;
        Ok(deck)
    }

    pub fn list_decks(&self) -> Result<Vec<Deck>, StorageError> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, name, parent_id, options_json FROM decks ORDER BY name")?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, Option<String>>(2)?,
                row.get::<_, String>(3)?,
            ))
        })?;
        let mut decks = Vec::new();
        for row in rows {
            let (id, name, parent_id, options_json) = row?;
            decks.push(Deck {
                id: Uuid::parse_str(&id).unwrap(),
                name,
                parent_id: parent_id.map(|s| Uuid::parse_str(&s).unwrap()),
                options: serde_json::from_str(&options_json)?,
            });
        }
        Ok(decks)
    }

    pub fn get_deck(&self, id: Uuid) -> Result<Deck, StorageError> {
        self.list_decks()?
            .into_iter()
            .find(|d| d.id == id)
            .ok_or_else(|| StorageError::NotFound(format!("deck {id}")))
    }

    pub fn update_deck_options(&self, id: Uuid, options: &DeckOptions) -> Result<(), StorageError> {
        let n = self.conn.execute(
            "UPDATE decks SET options_json = ?1 WHERE id = ?2",
            params![serde_json::to_string(options)?, id.to_string()],
        )?;
        if n == 0 {
            return Err(StorageError::NotFound(format!("deck {id}")));
        }
        Ok(())
    }

    pub fn deck_counts(&self, deck_id: Uuid, now: DateTime<Utc>) -> Result<DeckCounts, StorageError> {
        let cards = self.cards_for_deck(deck_id)?;
        let mut counts = DeckCounts {
            new: 0,
            learning: 0,
            review: 0,
        };
        for card in &cards {
            if !Scheduler::is_due(card, now) {
                continue;
            }
            match card.state {
                CardState::New => counts.new += 1,
                CardState::Learning | CardState::Relearning => counts.learning += 1,
                CardState::Review => counts.review += 1,
            }
        }
        Ok(counts)
    }

    // --- Note types ---

    pub fn create_note_type(&self, name: &str) -> Result<NoteType, StorageError> {
        let nt = NoteType {
            id: Uuid::new_v4(),
            name: name.to_string(),
            fields: vec![
                NoteTypeField {
                    name: "Front".into(),
                    ord: 0,
                },
                NoteTypeField {
                    name: "Back".into(),
                    ord: 1,
                },
            ],
            templates: vec![CardTemplate {
                id: Uuid::new_v4(),
                name: "Card 1".into(),
                ord: 0,
                front: "{{Front}}".into(),
                back: "{{FrontSide}}<hr id=answer>{{Back}}".into(),
            }],
            css: ".card { font-family: arial; font-size: 20px; text-align: center; }".into(),
        };
        self.save_note_type(&nt)?;
        Ok(nt)
    }

    pub fn save_note_type(&self, nt: &NoteType) -> Result<(), StorageError> {
        self.conn.execute(
            "INSERT OR REPLACE INTO note_types (id, name, fields_json, templates_json, css) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                nt.id.to_string(),
                nt.name,
                serde_json::to_string(&nt.fields)?,
                serde_json::to_string(&nt.templates)?,
                nt.css,
            ],
        )?;
        Ok(())
    }

    pub fn list_note_types(&self) -> Result<Vec<NoteType>, StorageError> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, name, fields_json, templates_json, css FROM note_types ORDER BY name")?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
            ))
        })?;
        let mut types = Vec::new();
        for row in rows {
            let (id, name, fields_json, templates_json, css) = row?;
            types.push(NoteType {
                id: Uuid::parse_str(&id).unwrap(),
                name,
                fields: serde_json::from_str(&fields_json)?,
                templates: serde_json::from_str(&templates_json)?,
                css,
            });
        }
        Ok(types)
    }

    pub fn get_note_type(&self, id: Uuid) -> Result<NoteType, StorageError> {
        self.list_note_types()?
            .into_iter()
            .find(|nt| nt.id == id)
            .ok_or_else(|| StorageError::NotFound(format!("note_type {id}")))
    }

    // --- Notes ---

    pub fn add_note(
        &self,
        note_type_id: Uuid,
        deck_id: Uuid,
        field_values: Vec<String>,
        tags: Vec<String>,
    ) -> Result<(Note, Vec<Card>), StorageError> {
        let nt = self.get_note_type(note_type_id)?;
        let now = Utc::now();
        let note = Note {
            id: Uuid::new_v4(),
            note_type_id,
            deck_id,
            field_values,
            tags,
            created_at: now,
            updated_at: now,
        };
        self.conn.execute(
            "INSERT INTO notes (id, note_type_id, deck_id, field_values_json, tags_json, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                note.id.to_string(),
                note.note_type_id.to_string(),
                note.deck_id.to_string(),
                serde_json::to_string(&note.field_values)?,
                serde_json::to_string(&note.tags)?,
                note.created_at.to_rfc3339(),
                note.updated_at.to_rfc3339(),
            ],
        )?;

        let mut cards = Vec::new();
        for tmpl in &nt.templates {
            let card = Card::new(note.id, tmpl.id, deck_id);
            self.insert_card(&card)?;
            cards.push(card);
        }
        Ok((note, cards))
    }

    fn insert_card(&self, card: &Card) -> Result<(), StorageError> {
        self.conn.execute(
            "INSERT INTO cards (id, note_id, template_id, deck_id, state, due, interval_days, ease_factor, reps, lapses, learning_step, last_reviewed_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![
                card.id.to_string(),
                card.note_id.to_string(),
                card.template_id.to_string(),
                card.deck_id.to_string(),
                state_str(card.state),
                card.due,
                card.interval,
                card.ease_factor,
                card.reps,
                card.lapses,
                card.learning_step,
                card.last_reviewed_at.map(|t| t.to_rfc3339()),
            ],
        )?;
        Ok(())
    }

    pub fn get_note(&self, id: Uuid) -> Result<Note, StorageError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, note_type_id, deck_id, field_values_json, tags_json, created_at, updated_at FROM notes WHERE id = ?1",
        )?;
        let row = stmt.query_row(params![id.to_string()], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, String>(5)?,
                row.get::<_, String>(6)?,
            ))
        })?;
        let (id_s, nt_id, deck_id, fv, tags, created, updated) = row;
        Ok(Note {
            id: Uuid::parse_str(&id_s).unwrap(),
            note_type_id: Uuid::parse_str(&nt_id).unwrap(),
            deck_id: Uuid::parse_str(&deck_id).unwrap(),
            field_values: serde_json::from_str(&fv)?,
            tags: serde_json::from_str(&tags)?,
            created_at: DateTime::parse_from_rfc3339(&created)
                .map(|d| d.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
            updated_at: DateTime::parse_from_rfc3339(&updated)
                .map(|d| d.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
        })
    }

    pub fn list_notes(&self, deck_id: Option<Uuid>) -> Result<Vec<Note>, StorageError> {
        let mut notes = Vec::new();
        if let Some(deck_id) = deck_id {
            let mut stmt = self.conn.prepare(
                "SELECT id FROM notes WHERE deck_id = ?1 ORDER BY updated_at DESC",
            )?;
            let ids: Vec<String> = stmt
                .query_map(params![deck_id.to_string()], |row| row.get(0))?
                .filter_map(|r| r.ok())
                .collect();
            for id in ids {
                notes.push(self.get_note(Uuid::parse_str(&id).unwrap())?);
            }
        } else {
            let mut stmt = self.conn.prepare("SELECT id FROM notes ORDER BY updated_at DESC")?;
            let ids: Vec<String> = stmt
                .query_map([], |row| row.get(0))?
                .filter_map(|r| r.ok())
                .collect();
            for id in ids {
                notes.push(self.get_note(Uuid::parse_str(&id).unwrap())?);
            }
        }
        Ok(notes)
    }

    // --- Cards ---

    fn row_to_card(row: &rusqlite::Row<'_>) -> rusqlite::Result<Card> {
        Ok(Card {
            id: Uuid::parse_str(&row.get::<_, String>(0)?).unwrap(),
            note_id: Uuid::parse_str(&row.get::<_, String>(1)?).unwrap(),
            template_id: Uuid::parse_str(&row.get::<_, String>(2)?).unwrap(),
            deck_id: Uuid::parse_str(&row.get::<_, String>(3)?).unwrap(),
            state: parse_state(&row.get::<_, String>(4)?),
            due: row.get(5)?,
            interval: row.get(6)?,
            ease_factor: row.get(7)?,
            reps: row.get(8)?,
            lapses: row.get(9)?,
            learning_step: row.get(10)?,
            last_reviewed_at: row
                .get::<_, Option<String>>(11)?
                .and_then(|s| DateTime::parse_from_rfc3339(&s).ok())
                .map(|d| d.with_timezone(&Utc)),
        })
    }

    pub fn get_card(&self, id: Uuid) -> Result<Card, StorageError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, note_id, template_id, deck_id, state, due, interval_days, ease_factor, reps, lapses, learning_step, last_reviewed_at FROM cards WHERE id = ?1",
        )?;
        let card = stmt.query_row(params![id.to_string()], Self::row_to_card)?;
        Ok(card)
    }

    pub fn cards_for_deck(&self, deck_id: Uuid) -> Result<Vec<Card>, StorageError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, note_id, template_id, deck_id, state, due, interval_days, ease_factor, reps, lapses, learning_step, last_reviewed_at FROM cards WHERE deck_id = ?1",
        )?;
        let rows = stmt.query_map(params![deck_id.to_string()], Self::row_to_card)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(StorageError::from)
    }

    pub fn list_cards(
        &self,
        deck_id: Option<Uuid>,
        state: Option<CardState>,
    ) -> Result<Vec<Card>, StorageError> {
        let mut sql = "SELECT id, note_id, template_id, deck_id, state, due, interval_days, ease_factor, reps, lapses, learning_step, last_reviewed_at FROM cards WHERE 1=1".to_string();
        let mut param_values: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();
        if let Some(deck_id) = deck_id {
            sql.push_str(" AND deck_id = ?");
            param_values.push(Box::new(deck_id.to_string()));
        }
        if let Some(state) = state {
            sql.push_str(" AND state = ?");
            param_values.push(Box::new(state_str(state).to_string()));
        }
        sql.push_str(" ORDER BY due");
        let mut stmt = self.conn.prepare(&sql)?;
        let params_ref: Vec<&dyn rusqlite::types::ToSql> =
            param_values.iter().map(|p| p.as_ref()).collect();
        let rows = stmt.query_map(params_ref.as_slice(), Self::row_to_card)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(StorageError::from)
    }

    pub fn next_due_card(&self, deck_id: Uuid, now: DateTime<Utc>) -> Result<Option<Card>, StorageError> {
        let deck = self.get_deck(deck_id)?;
        let cards = self.cards_for_deck(deck_id)?;
        let mut due: Vec<Card> = cards
            .into_iter()
            .filter(|c| Scheduler::is_due(c, now))
            .collect();

        due.sort_by_key(|c| match c.state {
            CardState::Learning | CardState::Relearning => (0, c.due),
            CardState::Review => (1, c.due),
            CardState::New => (2, c.due),
        });

        // Apply daily limits (simplified: count reviews done today from logs)
        let new_limit = deck.options.new_per_day as usize;
        let review_limit = deck.options.reviews_per_day as usize;
        let mut new_seen = 0usize;
        let mut review_seen = 0usize;

        for card in due {
            match card.state {
                CardState::New if new_seen < new_limit => {
                    new_seen += 1;
                    return Ok(Some(card));
                }
                CardState::Learning | CardState::Relearning => return Ok(Some(card)),
                CardState::Review if review_seen < review_limit => {
                    review_seen += 1;
                    return Ok(Some(card));
                }
                CardState::New => {}
                CardState::Review => {}
            }
        }
        Ok(None)
    }

    pub fn answer_card(
        &self,
        card_id: Uuid,
        rating: Rating,
        now: DateTime<Utc>,
    ) -> Result<ReviewLog, StorageError> {
        let mut card = self.get_card(card_id)?;
        let deck = self.get_deck(card.deck_id)?;
        let log = Scheduler::answer_card(&mut card, rating, &deck.options, now)
            .map_err(|_| StorageError::NotFound("invalid rating".into()))?;

        self.conn.execute(
            "UPDATE cards SET state = ?1, due = ?2, interval_days = ?3, ease_factor = ?4, reps = ?5, lapses = ?6, learning_step = ?7, last_reviewed_at = ?8 WHERE id = ?9",
            params![
                state_str(card.state),
                card.due,
                card.interval,
                card.ease_factor,
                card.reps,
                card.lapses,
                card.learning_step,
                card.last_reviewed_at.map(|t| t.to_rfc3339()),
                card.id.to_string(),
            ],
        )?;

        self.conn.execute(
            "INSERT INTO review_logs (id, card_id, rating, state_before, state_after, interval_days, ease_factor, reviewed_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                log.id.to_string(),
                log.card_id.to_string(),
                log.rating as u8,
                state_str(log.state_before),
                state_str(log.state_after),
                log.interval,
                log.ease_factor,
                log.reviewed_at.to_rfc3339(),
            ],
        )?;

        Ok(log)
    }
}

fn state_str(state: CardState) -> &'static str {
    match state {
        CardState::New => "new",
        CardState::Learning => "learning",
        CardState::Review => "review",
        CardState::Relearning => "relearning",
    }
}

fn parse_state(s: &str) -> CardState {
    match s {
        "learning" => CardState::Learning,
        "review" => CardState::Review,
        "relearning" => CardState::Relearning,
        _ => CardState::New,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anki_core::Rating;

    #[test]
    fn create_deck_and_note() {
        let col = Collection::open_in_memory().unwrap();
        let deck = col.create_deck("Test", None).unwrap();
        let nt = col.create_note_type("Basic").unwrap();
        let (note, cards) = col
            .add_note(nt.id, deck.id, vec!["Q".into(), "A".into()], vec![])
            .unwrap();
        assert_eq!(note.field_values[0], "Q");
        assert_eq!(cards.len(), 1);
    }

    #[test]
    fn review_flow() {
        let col = Collection::open_in_memory().unwrap();
        let deck = col.create_deck("Test", None).unwrap();
        let nt = col.create_note_type("Basic").unwrap();
        let (_, cards) = col
            .add_note(nt.id, deck.id, vec!["Q".into(), "A".into()], vec![])
            .unwrap();
        let now = Utc::now();
        let due = col.next_due_card(deck.id, now).unwrap();
        assert!(due.is_some());
        col.answer_card(cards[0].id, Rating::Good, now).unwrap();
        let card = col.get_card(cards[0].id).unwrap();
        assert_ne!(card.state, CardState::New);
    }
}
