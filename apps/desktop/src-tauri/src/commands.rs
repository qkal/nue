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
