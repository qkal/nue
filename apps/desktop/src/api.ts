import { invoke } from "@tauri-apps/api/core";

export interface DeckOptions {
  new_per_day: number;
  reviews_per_day: number;
  learning_steps: number[];
  relearning_steps: number[];
  graduating_interval: number;
  easy_interval: number;
  starting_ease: number;
  hard_interval_factor: number;
  easy_bonus: number;
  bury_siblings: boolean;
}

export interface DeckDto {
  id: string;
  name: string;
  parent_id: string | null;
  options: DeckOptions;
}

export interface DeckCounts {
  new: number;
  learning: number;
  review: number;
}

export interface NoteTypeField {
  name: string;
  ord: number;
}

export interface TemplateDto {
  id: string;
  name: string;
  ord: number;
  front: string;
  back: string;
}

export interface NoteTypeDto {
  id: string;
  name: string;
  fields: NoteTypeField[];
  templates: TemplateDto[];
  css: string;
}

export interface NoteDto {
  id: string;
  note_type_id: string;
  deck_id: string;
  field_values: string[];
  tags: string[];
}

export interface CardDto {
  id: string;
  note_id: string;
  template_id: string;
  deck_id: string;
  state: string;
  due: number;
  interval: number;
  ease_factor: number;
  reps: number;
  lapses: number;
}

export interface RenderedCard {
  question_html: string;
  answer_html: string;
  css: string;
  media_refs: string[];
}

export interface StudyCardDto {
  card: CardDto;
  rendered: RenderedCard;
}

export const api = {
  listDecks: () => invoke<DeckDto[]>("list_decks"),
  createDeck: (name: string) => invoke<DeckDto>("create_deck", { name }),
  getDeckCounts: (deckId: string) =>
    invoke<DeckCounts>("get_deck_counts", { deckId }),
  updateDeckOptions: (deckId: string, options: DeckOptions) =>
    invoke<void>("update_deck_options", { deckId, options }),
  listNoteTypes: () => invoke<NoteTypeDto[]>("list_note_types"),
  createNoteType: (name: string) =>
    invoke<NoteTypeDto>("create_note_type", { name }),
  saveNoteType: (noteType: NoteTypeDto) =>
    invoke<void>("save_note_type", { noteType }),
  addNote: (
    noteTypeId: string,
    deckId: string,
    fieldValues: string[],
    tags: string[],
  ) =>
    invoke<NoteDto>("add_note", {
      noteTypeId,
      deckId,
      fieldValues,
      tags,
    }),
  listNotes: (deckId?: string) =>
    invoke<NoteDto[]>("list_notes", { deckId: deckId ?? null }),
  listCards: (deckId?: string, stateFilter?: string) =>
    invoke<CardDto[]>("list_cards", {
      deckId: deckId ?? null,
      stateFilter: stateFilter ?? null,
    }),
  getNextCard: (deckId: string) =>
    invoke<StudyCardDto | null>("get_next_card", { deckId }),
  answerCard: (cardId: string, rating: number) =>
    invoke<void>("answer_card", { cardId, rating }),
};
