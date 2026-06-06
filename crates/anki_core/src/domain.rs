use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CardState {
    New,
    Learning,
    Review,
    Relearning,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum Rating {
    Again = 1,
    Hard = 2,
    Good = 3,
    Easy = 4,
}

impl TryFrom<u8> for Rating {
    type Error = ();

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Rating::Again),
            2 => Ok(Rating::Hard),
            3 => Ok(Rating::Good),
            4 => Ok(Rating::Easy),
            _ => Err(()),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeckOptions {
    pub new_per_day: u32,
    pub reviews_per_day: u32,
    /// Learning steps in seconds, e.g. [60, 600] = 1m, 10m
    pub learning_steps: Vec<u32>,
    pub relearning_steps: Vec<u32>,
    pub graduating_interval: u32,
    pub easy_interval: u32,
    pub starting_ease: f32,
    pub hard_interval_factor: f32,
    pub easy_bonus: f32,
    pub bury_siblings: bool,
}

impl Default for DeckOptions {
    fn default() -> Self {
        Self {
            new_per_day: 20,
            reviews_per_day: 200,
            learning_steps: vec![60, 600],
            relearning_steps: vec![600],
            graduating_interval: 1,
            easy_interval: 4,
            starting_ease: 2.5,
            hard_interval_factor: 1.2,
            easy_bonus: 1.3,
            bury_siblings: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Deck {
    pub id: Uuid,
    pub name: String,
    pub parent_id: Option<Uuid>,
    pub options: DeckOptions,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoteTypeField {
    pub name: String,
    pub ord: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CardTemplate {
    pub id: Uuid,
    pub name: String,
    pub ord: u32,
    pub front: String,
    pub back: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoteType {
    pub id: Uuid,
    pub name: String,
    pub fields: Vec<NoteTypeField>,
    pub templates: Vec<CardTemplate>,
    pub css: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Note {
    pub id: Uuid,
    pub note_type_id: Uuid,
    pub deck_id: Uuid,
    pub field_values: Vec<String>,
    pub tags: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Card {
    pub id: Uuid,
    pub note_id: Uuid,
    pub template_id: Uuid,
    pub deck_id: Uuid,
    pub state: CardState,
    /// Due timestamp for learning/relearning; day number for review
    pub due: i64,
    pub interval: u32,
    pub ease_factor: f32,
    pub reps: u32,
    pub lapses: u32,
    pub learning_step: u32,
    pub last_reviewed_at: Option<DateTime<Utc>>,
}

impl Card {
    pub fn new(note_id: Uuid, template_id: Uuid, deck_id: Uuid) -> Self {
        Self {
            id: Uuid::new_v4(),
            note_id,
            template_id,
            deck_id,
            state: CardState::New,
            due: 0,
            interval: 0,
            ease_factor: 2.5,
            reps: 0,
            lapses: 0,
            learning_step: 0,
            last_reviewed_at: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewLog {
    pub id: Uuid,
    pub card_id: Uuid,
    pub rating: Rating,
    pub state_before: CardState,
    pub state_after: CardState,
    pub interval: u32,
    pub ease_factor: f32,
    pub reviewed_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeckCounts {
    pub new: u32,
    pub learning: u32,
    pub review: u32,
}
