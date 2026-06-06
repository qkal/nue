/// Integration tests for the desktop app command logic.
///
/// These tests bypass the Tauri State machinery and exercise the storage
/// and domain layers directly – mirroring exactly what each `#[tauri::command]`
/// does internally.
#[cfg(test)]
mod integration {
    use anki_core::{CardState, DeckOptions, Rating};
    use chrono::Utc;
    use storage::Collection;
    use uuid::Uuid;

    fn open_col() -> Collection {
        Collection::open_in_memory().expect("in-memory collection should open")
    }

    // ── Deck operations ───────────────────────────────────────────────────────

    #[test]
    fn list_decks_initially_empty() {
        let col = open_col();
        let decks = col.list_decks().expect("list_decks failed");
        assert!(decks.is_empty(), "new collection should have no decks");
    }

    #[test]
    fn create_and_list_deck() {
        let col = open_col();
        let deck = col.create_deck("Japanese", None).expect("create_deck failed");
        assert_eq!(deck.name, "Japanese");
        assert!(deck.parent_id.is_none());

        let decks = col.list_decks().expect("list_decks failed");
        assert_eq!(decks.len(), 1);
        assert_eq!(decks[0].id, deck.id);
    }

    #[test]
    fn create_deck_name_stored_correctly() {
        let col = open_col();
        let name = "Spanish::Verbs";
        let deck = col.create_deck(name, None).expect("create_deck failed");
        assert_eq!(deck.name, name);
    }

    #[test]
    fn get_deck_counts_new_deck_all_zero() {
        let col = open_col();
        let deck = col.create_deck("Empty", None).expect("create_deck failed");
        let counts = col
            .deck_counts(deck.id, Utc::now())
            .expect("deck_counts failed");
        assert_eq!(counts.new, 0);
        assert_eq!(counts.learning, 0);
        assert_eq!(counts.review, 0);
    }

    #[test]
    fn get_deck_counts_after_adding_note() {
        let col = open_col();
        let deck = col.create_deck("Vocab", None).expect("create_deck failed");
        let nt = col
            .create_note_type("Basic")
            .expect("create_note_type failed");
        col.add_note(
            nt.id,
            deck.id,
            vec!["Hello".to_string(), "World".to_string()],
            vec![],
        )
        .expect("add_note failed");

        let counts = col
            .deck_counts(deck.id, Utc::now())
            .expect("deck_counts failed");
        // A freshly added note produces at least one new card
        assert!(
            counts.new > 0,
            "expected at least one new card, got {:?}",
            counts
        );
    }

    #[test]
    fn update_deck_options_persists() {
        let col = open_col();
        let deck = col.create_deck("Test", None).expect("create_deck failed");
        let mut opts = DeckOptions::default();
        opts.new_per_day = 5;
        col.update_deck_options(deck.id, &opts)
            .expect("update_deck_options failed");

        let updated = col.get_deck(deck.id).expect("get_deck failed");
        assert_eq!(updated.options.new_per_day, 5);
    }

    #[test]
    fn get_deck_with_nonexistent_id_errors() {
        let col = open_col();
        let fake_id = Uuid::new_v4();
        let result = col.get_deck(fake_id);
        assert!(result.is_err(), "getting a non-existent deck should fail");
    }

    // ── Note type operations ──────────────────────────────────────────────────

    #[test]
    fn list_note_types_initially_empty() {
        let col = open_col();
        let types = col.list_note_types().expect("list_note_types failed");
        assert!(types.is_empty());
    }

    #[test]
    fn create_and_list_note_type() {
        let col = open_col();
        let nt = col
            .create_note_type("Basic")
            .expect("create_note_type failed");
        assert_eq!(nt.name, "Basic");

        let types = col.list_note_types().expect("list_note_types failed");
        assert_eq!(types.len(), 1);
        assert_eq!(types[0].id, nt.id);
    }

    #[test]
    fn create_note_type_default_fields_and_templates_created() {
        let col = open_col();
        let nt = col
            .create_note_type("Basic")
            .expect("create_note_type failed");
        // The scaffolded create_note_type should produce at least one field and one template
        assert!(!nt.fields.is_empty(), "note type should have fields");
        assert!(!nt.templates.is_empty(), "note type should have templates");
    }

    #[test]
    fn save_note_type_persists_changes() {
        let col = open_col();
        let mut nt = col
            .create_note_type("Basic")
            .expect("create_note_type failed");
        nt.css = ".card { font-size: 20px; }".to_string();
        col.save_note_type(&nt).expect("save_note_type failed");

        let loaded = col.get_note_type(nt.id).expect("get_note_type failed");
        assert_eq!(loaded.css, ".card { font-size: 20px; }");
    }

    #[test]
    fn get_note_type_nonexistent_errors() {
        let col = open_col();
        let result = col.get_note_type(Uuid::new_v4());
        assert!(result.is_err());
    }

    // ── Note operations ───────────────────────────────────────────────────────

    #[test]
    fn add_note_creates_note_and_cards() {
        let col = open_col();
        let deck = col.create_deck("Deck", None).expect("create_deck failed");
        let nt = col
            .create_note_type("Basic")
            .expect("create_note_type failed");

        let (note, cards) = col
            .add_note(
                nt.id,
                deck.id,
                vec!["Q".to_string(), "A".to_string()],
                vec![],
            )
            .expect("add_note failed");

        assert_eq!(note.note_type_id, nt.id);
        assert_eq!(note.deck_id, deck.id);
        assert_eq!(note.field_values, vec!["Q", "A"]);
        // One card per template in the note type
        assert_eq!(cards.len(), nt.templates.len());
    }

    #[test]
    fn list_notes_without_filter_returns_all() {
        let col = open_col();
        let deck = col.create_deck("Deck", None).expect("create_deck failed");
        let nt = col
            .create_note_type("Basic")
            .expect("create_note_type failed");

        col.add_note(nt.id, deck.id, vec!["a".to_string(), "b".to_string()], vec![])
            .expect("add_note failed");
        col.add_note(nt.id, deck.id, vec!["c".to_string(), "d".to_string()], vec![])
            .expect("add_note failed");

        let notes = col.list_notes(None).expect("list_notes failed");
        assert_eq!(notes.len(), 2);
    }

    #[test]
    fn list_notes_filtered_by_deck() {
        let col = open_col();
        let deck1 = col.create_deck("Deck1", None).expect("create_deck failed");
        let deck2 = col.create_deck("Deck2", None).expect("create_deck failed");
        let nt = col
            .create_note_type("Basic")
            .expect("create_note_type failed");

        col.add_note(nt.id, deck1.id, vec!["d1".to_string(), "x".to_string()], vec![])
            .expect("add_note failed");
        col.add_note(nt.id, deck2.id, vec!["d2".to_string(), "y".to_string()], vec![])
            .expect("add_note failed");

        let notes = col.list_notes(Some(deck1.id)).expect("list_notes failed");
        assert_eq!(notes.len(), 1);
        assert_eq!(notes[0].field_values[0], "d1");
    }

    #[test]
    fn get_note_nonexistent_errors() {
        let col = open_col();
        let result = col.get_note(Uuid::new_v4());
        assert!(result.is_err());
    }

    // ── Card operations ───────────────────────────────────────────────────────

    #[test]
    fn list_cards_returns_cards_for_deck() {
        let col = open_col();
        let deck = col.create_deck("Deck", None).expect("create_deck failed");
        let nt = col
            .create_note_type("Basic")
            .expect("create_note_type failed");

        col.add_note(nt.id, deck.id, vec!["Q".to_string(), "A".to_string()], vec![])
            .expect("add_note failed");

        let cards = col
            .list_cards(Some(deck.id), None)
            .expect("list_cards failed");
        assert!(!cards.is_empty(), "should have at least one card");
        for card in &cards {
            assert_eq!(card.deck_id, deck.id);
        }
    }

    #[test]
    fn list_cards_filtered_by_state() {
        let col = open_col();
        let deck = col.create_deck("Deck", None).expect("create_deck failed");
        let nt = col
            .create_note_type("Basic")
            .expect("create_note_type failed");

        col.add_note(nt.id, deck.id, vec!["Q".to_string(), "A".to_string()], vec![])
            .expect("add_note failed");

        let new_cards = col
            .list_cards(Some(deck.id), Some(CardState::New))
            .expect("list_cards filtered failed");
        assert!(!new_cards.is_empty(), "freshly added cards should be New");

        let review_cards = col
            .list_cards(Some(deck.id), Some(CardState::Review))
            .expect("list_cards filtered failed");
        assert!(
            review_cards.is_empty(),
            "no cards should be in Review state yet"
        );
    }

    #[test]
    fn next_due_card_returns_new_card() {
        let col = open_col();
        let deck = col.create_deck("Deck", None).expect("create_deck failed");
        let nt = col
            .create_note_type("Basic")
            .expect("create_note_type failed");

        col.add_note(nt.id, deck.id, vec!["Q".to_string(), "A".to_string()], vec![])
            .expect("add_note failed");

        let card = col
            .next_due_card(deck.id, Utc::now())
            .expect("next_due_card failed");
        assert!(
            card.is_some(),
            "should have a card due for a freshly added note"
        );
    }

    #[test]
    fn next_due_card_empty_deck_returns_none() {
        let col = open_col();
        let deck = col.create_deck("Empty", None).expect("create_deck failed");

        let card = col
            .next_due_card(deck.id, Utc::now())
            .expect("next_due_card on empty deck failed");
        assert!(card.is_none(), "empty deck should have no due cards");
    }

    #[test]
    fn answer_card_transitions_state() {
        let col = open_col();
        let deck = col.create_deck("Deck", None).expect("create_deck failed");
        let nt = col
            .create_note_type("Basic")
            .expect("create_note_type failed");

        col.add_note(nt.id, deck.id, vec!["Q".to_string(), "A".to_string()], vec![])
            .expect("add_note failed");

        let card = col
            .next_due_card(deck.id, Utc::now())
            .expect("next_due_card failed")
            .expect("should have a card");

        let log = col
            .answer_card(card.id, Rating::Good, Utc::now())
            .expect("answer_card failed");
        assert_eq!(log.state_before, CardState::New);
        // After answering Good on a New card it enters a Learning step
        assert_ne!(log.state_after, CardState::New);
    }

    #[test]
    fn answer_card_nonexistent_errors() {
        let col = open_col();
        let result = col.answer_card(Uuid::new_v4(), Rating::Good, Utc::now());
        assert!(result.is_err(), "answering a non-existent card should fail");
    }

    #[test]
    fn get_card_round_trips_fields() {
        let col = open_col();
        let deck = col.create_deck("Deck", None).expect("create_deck failed");
        let nt = col
            .create_note_type("Basic")
            .expect("create_note_type failed");

        let (_, cards) = col
            .add_note(nt.id, deck.id, vec!["Q".to_string(), "A".to_string()], vec![])
            .expect("add_note failed");
        let original = &cards[0];

        let fetched = col.get_card(original.id).expect("get_card failed");
        assert_eq!(fetched.id, original.id);
        assert_eq!(fetched.note_id, original.note_id);
        assert_eq!(fetched.deck_id, deck.id);
        assert_eq!(fetched.state, CardState::New);
    }

    // ── Rating TryFrom<u8> edge cases ─────────────────────────────────────────

    #[test]
    fn rating_try_from_valid_values() {
        assert_eq!(Rating::try_from(1u8), Ok(Rating::Again));
        assert_eq!(Rating::try_from(2u8), Ok(Rating::Hard));
        assert_eq!(Rating::try_from(3u8), Ok(Rating::Good));
        assert_eq!(Rating::try_from(4u8), Ok(Rating::Easy));
    }

    #[test]
    fn rating_try_from_zero_errors() {
        assert!(Rating::try_from(0u8).is_err());
    }

    #[test]
    fn rating_try_from_out_of_range_errors() {
        assert!(Rating::try_from(5u8).is_err());
        assert!(Rating::try_from(255u8).is_err());
    }
}
