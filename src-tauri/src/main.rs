#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// Plugin registration, tray, hotkey, and full setup is in Task 10.
// This stub exists only to verify the project compiles.
mod settings;
mod db;
mod keychain;
mod audio;
mod ai_edit;
mod injection;
mod transcription;
mod state;
mod commands;

fn main() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
