use anki_core::{CardState, DeckOptions, Rating, RenderedCard, TemplateRenderer};
use chrono::Utc;
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use storage::Collection;
use tauri::State;
use uuid::Uuid;

use crate::state::AppState;

#[derive(Debug, Serialize, Deserialize)]
pub struct DeckDto {
    pub id: String,
    pub name: String,
    pub parent_id: Option<String>,
    pub options: DeckOptions,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DeckWithCountsDto {
    pub deck: DeckDto,
    pub counts: anki_core::DeckCounts,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NoteTypeDto {
    pub id: String,
    pub name: String,
    pub fields: Vec<anki_core::NoteTypeField>,
    pub templates: Vec<TemplateDto>,
    pub css: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TemplateDto {
    pub id: String,
    pub name: String,
    pub ord: u32,
    pub front: String,
    pub back: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NoteDto {
    pub id: String,
    pub note_type_id: String,
    pub deck_id: String,
    pub field_values: Vec<String>,
    pub tags: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CardDto {
    pub id: String,
    pub note_id: String,
    pub template_id: String,
    pub deck_id: String,
    pub state: String,
    pub due: i64,
    pub interval: u32,
    pub ease_factor: f32,
    pub reps: u32,
    pub lapses: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct StudyCardDto {
    pub card: CardDto,
    pub rendered: RenderedCard,
}

fn with_collection<F, T>(state: &State<'_, Mutex<AppState>>, f: F) -> Result<T, String>
where
    F: FnOnce(&Collection) -> Result<T, String>,
{
    let guard = state.lock();
    f(&guard.collection)
}

#[tauri::command]
pub fn list_decks(state: State<'_, Mutex<AppState>>) -> Result<Vec<DeckDto>, String> {
    with_collection(&state, |col| {
        col.list_decks()
            .map(|decks| {
                decks
                    .into_iter()
                    .map(|d| DeckDto {
                        id: d.id.to_string(),
                        name: d.name,
                        parent_id: d.parent_id.map(|id| id.to_string()),
                        options: d.options,
                    })
                    .collect()
            })
            .map_err(|e| e.to_string())
    })
}

#[tauri::command]
pub fn create_deck(
    state: State<'_, Mutex<AppState>>,
    name: String,
) -> Result<DeckDto, String> {
    with_collection(&state, |col| {
        col.create_deck(&name, None)
            .map(|d| DeckDto {
                id: d.id.to_string(),
                name: d.name,
                parent_id: None,
                options: d.options,
            })
            .map_err(|e| e.to_string())
    })
}

#[tauri::command]
pub fn get_deck_counts(
    state: State<'_, Mutex<AppState>>,
    deck_id: String,
) -> Result<anki_core::DeckCounts, String> {
    with_collection(&state, |col| {
        let id = Uuid::parse_str(&deck_id).map_err(|e| e.to_string())?;
        col.deck_counts(id, Utc::now()).map_err(|e| e.to_string())
    })
}

#[tauri::command]
pub fn update_deck_options(
    state: State<'_, Mutex<AppState>>,
    deck_id: String,
    options: DeckOptions,
) -> Result<(), String> {
    with_collection(&state, |col| {
        let id = Uuid::parse_str(&deck_id).map_err(|e| e.to_string())?;
        col.update_deck_options(id, &options)
            .map_err(|e| e.to_string())
    })
}

#[tauri::command]
pub fn list_note_types(state: State<'_, Mutex<AppState>>) -> Result<Vec<NoteTypeDto>, String> {
    with_collection(&state, |col| {
        col.list_note_types()
            .map(|types| {
                types
                    .into_iter()
                    .map(|nt| NoteTypeDto {
                        id: nt.id.to_string(),
                        name: nt.name,
                        fields: nt.fields,
                        templates: nt
                            .templates
                            .into_iter()
                            .map(|t| TemplateDto {
                                id: t.id.to_string(),
                                name: t.name,
                                ord: t.ord,
                                front: t.front,
                                back: t.back,
                            })
                            .collect(),
                        css: nt.css,
                    })
                    .collect()
            })
            .map_err(|e| e.to_string())
    })
}

#[tauri::command]
pub fn create_note_type(
    state: State<'_, Mutex<AppState>>,
    name: String,
) -> Result<NoteTypeDto, String> {
    with_collection(&state, |col| {
        col.create_note_type(&name)
            .map(|nt| NoteTypeDto {
                id: nt.id.to_string(),
                name: nt.name,
                fields: nt.fields,
                templates: nt
                    .templates
                    .into_iter()
                    .map(|t| TemplateDto {
                        id: t.id.to_string(),
                        name: t.name,
                        ord: t.ord,
                        front: t.front,
                        back: t.back,
                    })
                    .collect(),
                css: nt.css,
            })
            .map_err(|e| e.to_string())
    })
}

#[tauri::command]
pub fn save_note_type(
    state: State<'_, Mutex<AppState>>,
    note_type: NoteTypeDto,
) -> Result<(), String> {
    with_collection(&state, |col| {
        let nt = anki_core::NoteType {
            id: Uuid::parse_str(&note_type.id).map_err(|e| e.to_string())?,
            name: note_type.name,
            fields: note_type.fields,
            templates: note_type
                .templates
                .into_iter()
                .map(|t| anki_core::CardTemplate {
                    id: Uuid::parse_str(&t.id).unwrap_or_else(|_| Uuid::new_v4()),
                    name: t.name,
                    ord: t.ord,
                    front: t.front,
                    back: t.back,
                })
                .collect(),
            css: note_type.css,
        };
        col.save_note_type(&nt).map_err(|e| e.to_string())
    })
}

#[tauri::command]
pub fn add_note(
    state: State<'_, Mutex<AppState>>,
    note_type_id: String,
    deck_id: String,
    field_values: Vec<String>,
    tags: Vec<String>,
) -> Result<NoteDto, String> {
    with_collection(&state, |col| {
        let nt_id = Uuid::parse_str(&note_type_id).map_err(|e| e.to_string())?;
        let d_id = Uuid::parse_str(&deck_id).map_err(|e| e.to_string())?;
        col.add_note(nt_id, d_id, field_values, tags)
            .map(|(note, _)| NoteDto {
                id: note.id.to_string(),
                note_type_id: note.note_type_id.to_string(),
                deck_id: note.deck_id.to_string(),
                field_values: note.field_values,
                tags: note.tags,
            })
            .map_err(|e| e.to_string())
    })
}

#[tauri::command]
pub fn list_notes(
    state: State<'_, Mutex<AppState>>,
    deck_id: Option<String>,
) -> Result<Vec<NoteDto>, String> {
    with_collection(&state, |col| {
        let deck = deck_id
            .map(|s| Uuid::parse_str(&s).map_err(|e| e.to_string()))
            .transpose()?;
        col.list_notes(deck)
            .map(|notes| {
                notes
                    .into_iter()
                    .map(|n| NoteDto {
                        id: n.id.to_string(),
                        note_type_id: n.note_type_id.to_string(),
                        deck_id: n.deck_id.to_string(),
                        field_values: n.field_values,
                        tags: n.tags,
                    })
                    .collect()
            })
            .map_err(|e| e.to_string())
    })
}

#[tauri::command]
pub fn list_cards(
    state: State<'_, Mutex<AppState>>,
    deck_id: Option<String>,
    state_filter: Option<String>,
) -> Result<Vec<CardDto>, String> {
    with_collection(&state, |col| {
        let deck = deck_id
            .map(|s| Uuid::parse_str(&s).map_err(|e| e.to_string()))
            .transpose()?;
        let card_state = state_filter.as_deref().map(parse_state_filter);
        col.list_cards(deck, card_state)
            .map(|cards| cards.into_iter().map(card_to_dto).collect())
            .map_err(|e| e.to_string())
    })
}

#[tauri::command]
pub fn get_next_card(
    state: State<'_, Mutex<AppState>>,
    deck_id: String,
) -> Result<Option<StudyCardDto>, String> {
    with_collection(&state, |col| {
        let id = Uuid::parse_str(&deck_id).map_err(|e| e.to_string())?;
        let now = Utc::now();
        let card = col.next_due_card(id, now).map_err(|e| e.to_string())?;
        match card {
            None => Ok(None),
            Some(card) => {
                let note = col.get_note(card.note_id).map_err(|e| e.to_string())?;
                let nt = col
                    .get_note_type(note.note_type_id)
                    .map_err(|e| e.to_string())?;
                let template = nt
                    .templates
                    .iter()
                    .find(|t| t.id == card.template_id)
                    .ok_or_else(|| "template not found".to_string())?;
                let rendered = TemplateRenderer::render(&note, &nt, template);
                Ok(Some(StudyCardDto {
                    card: card_to_dto(card),
                    rendered,
                }))
            }
        }
    })
}

#[tauri::command]
pub fn render_card(
    state: State<'_, Mutex<AppState>>,
    card_id: String,
) -> Result<RenderedCard, String> {
    with_collection(&state, |col| {
        let id = Uuid::parse_str(&card_id).map_err(|e| e.to_string())?;
        let card = col.get_card(id).map_err(|e| e.to_string())?;
        let note = col.get_note(card.note_id).map_err(|e| e.to_string())?;
        let nt = col
            .get_note_type(note.note_type_id)
            .map_err(|e| e.to_string())?;
        let template = nt
            .templates
            .iter()
            .find(|t| t.id == card.template_id)
            .ok_or_else(|| "template not found".to_string())?;
        Ok(TemplateRenderer::render(&note, &nt, template))
    })
}

#[tauri::command]
pub fn answer_card(
    state: State<'_, Mutex<AppState>>,
    card_id: String,
    rating: u8,
) -> Result<(), String> {
    with_collection(&state, |col| {
        let id = Uuid::parse_str(&card_id).map_err(|e| e.to_string())?;
        let rating = Rating::try_from(rating).map_err(|_| "invalid rating".to_string())?;
        col.answer_card(id, rating, Utc::now())
            .map_err(|e| e.to_string())?;
        Ok(())
    })
}

fn card_to_dto(card: anki_core::Card) -> CardDto {
    CardDto {
        id: card.id.to_string(),
        note_id: card.note_id.to_string(),
        template_id: card.template_id.to_string(),
        deck_id: card.deck_id.to_string(),
        state: match card.state {
            CardState::New => "new",
            CardState::Learning => "learning",
            CardState::Review => "review",
            CardState::Relearning => "relearning",
        }
        .to_string(),
        due: card.due,
        interval: card.interval,
        ease_factor: card.ease_factor,
        reps: card.reps,
        lapses: card.lapses,
    }
}

fn parse_state_filter(s: &str) -> CardState {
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
    use anki_core::{Card, CardState};
    use uuid::Uuid;

    // ── parse_state_filter ────────────────────────────────────────────────────

    #[test]
    fn parse_state_filter_learning() {
        assert_eq!(parse_state_filter("learning"), CardState::Learning);
    }

    #[test]
    fn parse_state_filter_review() {
        assert_eq!(parse_state_filter("review"), CardState::Review);
    }

    #[test]
    fn parse_state_filter_relearning() {
        assert_eq!(parse_state_filter("relearning"), CardState::Relearning);
    }

    #[test]
    fn parse_state_filter_new_explicit() {
        // "new" is not a special case; the wildcard arm handles it → New
        assert_eq!(parse_state_filter("new"), CardState::New);
    }

    #[test]
    fn parse_state_filter_unknown_falls_back_to_new() {
        assert_eq!(parse_state_filter("invalid"), CardState::New);
        assert_eq!(parse_state_filter(""), CardState::New);
        assert_eq!(parse_state_filter("LEARNING"), CardState::New);
        assert_eq!(parse_state_filter("Review"), CardState::New);
    }

    // ── card_to_dto ───────────────────────────────────────────────────────────

    fn make_card(state: CardState) -> Card {
        let mut card = Card::new(Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        card.state = state;
        card
    }

    #[test]
    fn card_to_dto_new_state() {
        let card = make_card(CardState::New);
        let dto = card_to_dto(card.clone());
        assert_eq!(dto.state, "new");
        assert_eq!(dto.id, card.id.to_string());
        assert_eq!(dto.note_id, card.note_id.to_string());
        assert_eq!(dto.template_id, card.template_id.to_string());
        assert_eq!(dto.deck_id, card.deck_id.to_string());
    }

    #[test]
    fn card_to_dto_learning_state() {
        let card = make_card(CardState::Learning);
        let dto = card_to_dto(card);
        assert_eq!(dto.state, "learning");
    }

    #[test]
    fn card_to_dto_review_state() {
        let card = make_card(CardState::Review);
        let dto = card_to_dto(card);
        assert_eq!(dto.state, "review");
    }

    #[test]
    fn card_to_dto_relearning_state() {
        let card = make_card(CardState::Relearning);
        let dto = card_to_dto(card);
        assert_eq!(dto.state, "relearning");
    }

    #[test]
    fn card_to_dto_numeric_fields() {
        let mut card = Card::new(Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        card.due = 42;
        card.interval = 7;
        card.ease_factor = 1.8;
        card.reps = 3;
        card.lapses = 1;
        let dto = card_to_dto(card);
        assert_eq!(dto.due, 42);
        assert_eq!(dto.interval, 7);
        assert!((dto.ease_factor - 1.8_f32).abs() < 1e-6);
        assert_eq!(dto.reps, 3);
        assert_eq!(dto.lapses, 1);
    }

    #[test]
    fn card_to_dto_uuid_strings_are_valid() {
        let card = make_card(CardState::New);
        let dto = card_to_dto(card);
        // These must parse back without error.
        Uuid::parse_str(&dto.id).expect("id should be valid UUID");
        Uuid::parse_str(&dto.note_id).expect("note_id should be valid UUID");
        Uuid::parse_str(&dto.template_id).expect("template_id should be valid UUID");
        Uuid::parse_str(&dto.deck_id).expect("deck_id should be valid UUID");
    }

    // ── DTO serialization / deserialization ───────────────────────────────────

    #[test]
    fn deck_dto_roundtrip() {
        use anki_core::DeckOptions;
        let dto = DeckDto {
            id: Uuid::new_v4().to_string(),
            name: "Vocabulary".to_string(),
            parent_id: None,
            options: DeckOptions::default(),
        };
        let json = serde_json::to_string(&dto).expect("serialize DeckDto");
        let back: DeckDto = serde_json::from_str(&json).expect("deserialize DeckDto");
        assert_eq!(dto.id, back.id);
        assert_eq!(dto.name, back.name);
        assert!(back.parent_id.is_none());
    }

    #[test]
    fn deck_dto_with_parent_roundtrip() {
        use anki_core::DeckOptions;
        let parent_id = Uuid::new_v4().to_string();
        let dto = DeckDto {
            id: Uuid::new_v4().to_string(),
            name: "Child Deck".to_string(),
            parent_id: Some(parent_id.clone()),
            options: DeckOptions::default(),
        };
        let json = serde_json::to_string(&dto).unwrap();
        let back: DeckDto = serde_json::from_str(&json).unwrap();
        assert_eq!(back.parent_id, Some(parent_id));
    }

    #[test]
    fn note_dto_roundtrip() {
        let dto = NoteDto {
            id: Uuid::new_v4().to_string(),
            note_type_id: Uuid::new_v4().to_string(),
            deck_id: Uuid::new_v4().to_string(),
            field_values: vec!["front text".to_string(), "back text".to_string()],
            tags: vec!["tag1".to_string()],
        };
        let json = serde_json::to_string(&dto).expect("serialize NoteDto");
        let back: NoteDto = serde_json::from_str(&json).expect("deserialize NoteDto");
        assert_eq!(dto.field_values, back.field_values);
        assert_eq!(dto.tags, back.tags);
    }

    #[test]
    fn card_dto_roundtrip() {
        let dto = CardDto {
            id: Uuid::new_v4().to_string(),
            note_id: Uuid::new_v4().to_string(),
            template_id: Uuid::new_v4().to_string(),
            deck_id: Uuid::new_v4().to_string(),
            state: "review".to_string(),
            due: 1000,
            interval: 14,
            ease_factor: 2.5,
            reps: 5,
            lapses: 0,
        };
        let json = serde_json::to_string(&dto).expect("serialize CardDto");
        let back: CardDto = serde_json::from_str(&json).expect("deserialize CardDto");
        assert_eq!(dto.state, back.state);
        assert_eq!(dto.due, back.due);
        assert_eq!(dto.interval, back.interval);
        assert_eq!(dto.reps, back.reps);
        assert_eq!(dto.lapses, back.lapses);
    }

    #[test]
    fn template_dto_roundtrip() {
        let dto = TemplateDto {
            id: Uuid::new_v4().to_string(),
            name: "Card 1".to_string(),
            ord: 0,
            front: "{{Front}}".to_string(),
            back: "{{FrontSide}}<hr id=answer>{{Back}}".to_string(),
        };
        let json = serde_json::to_string(&dto).unwrap();
        let back: TemplateDto = serde_json::from_str(&json).unwrap();
        assert_eq!(dto.front, back.front);
        assert_eq!(dto.back, back.back);
        assert_eq!(dto.ord, back.ord);
    }

    #[test]
    fn note_type_dto_roundtrip() {
        let dto = NoteTypeDto {
            id: Uuid::new_v4().to_string(),
            name: "Basic".to_string(),
            fields: vec![
                anki_core::NoteTypeField { name: "Front".to_string(), ord: 0 },
                anki_core::NoteTypeField { name: "Back".to_string(), ord: 1 },
            ],
            templates: vec![TemplateDto {
                id: Uuid::new_v4().to_string(),
                name: "Card 1".to_string(),
                ord: 0,
                front: "{{Front}}".to_string(),
                back: "{{Back}}".to_string(),
            }],
            css: ".card { font-family: arial; }".to_string(),
        };
        let json = serde_json::to_string(&dto).unwrap();
        let back: NoteTypeDto = serde_json::from_str(&json).unwrap();
        assert_eq!(dto.name, back.name);
        assert_eq!(dto.fields.len(), back.fields.len());
        assert_eq!(dto.templates.len(), back.templates.len());
        assert_eq!(dto.css, back.css);
    }

    // ── Boundary / regression ─────────────────────────────────────────────────

    #[test]
    fn card_to_dto_default_new_card_numeric_values() {
        // Card::new initialises known defaults; verify they pass through to DTO.
        let note_id = Uuid::new_v4();
        let template_id = Uuid::new_v4();
        let deck_id = Uuid::new_v4();
        let card = Card::new(note_id, template_id, deck_id);
        let dto = card_to_dto(card);
        assert_eq!(dto.due, 0);
        assert_eq!(dto.interval, 0);
        assert!((dto.ease_factor - 2.5_f32).abs() < 1e-6);
        assert_eq!(dto.reps, 0);
        assert_eq!(dto.lapses, 0);
        assert_eq!(dto.state, "new");
    }

    #[test]
    fn parse_state_filter_whitespace_falls_back_to_new() {
        // Leading/trailing spaces are not trimmed; must fall to wildcard arm.
        assert_eq!(parse_state_filter(" learning"), CardState::New);
        assert_eq!(parse_state_filter("learning "), CardState::New);
    }

    #[test]
    fn note_dto_empty_fields_roundtrip() {
        let dto = NoteDto {
            id: Uuid::new_v4().to_string(),
            note_type_id: Uuid::new_v4().to_string(),
            deck_id: Uuid::new_v4().to_string(),
            field_values: vec![],
            tags: vec![],
        };
        let json = serde_json::to_string(&dto).unwrap();
        let back: NoteDto = serde_json::from_str(&json).unwrap();
        assert!(back.field_values.is_empty());
        assert!(back.tags.is_empty());
    }
}
