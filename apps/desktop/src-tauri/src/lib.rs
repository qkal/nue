mod commands;
mod state;
#[cfg(test)]
mod tests_integration;

use parking_lot::Mutex;
use state::AppState;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            let data_dir = storage::AppPaths::default_data_dir();
            let paths = storage::AppPaths::new(&data_dir);
            let collection = storage::Collection::open(&paths)
                .expect("failed to open collection database");
            app.manage(Mutex::new(AppState { collection }));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_decks,
            commands::create_deck,
            commands::get_deck_counts,
            commands::update_deck_options,
            commands::list_note_types,
            commands::create_note_type,
            commands::save_note_type,
            commands::add_note,
            commands::list_notes,
            commands::list_cards,
            commands::get_next_card,
            commands::render_card,
            commands::answer_card,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
