#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ai_edit;
mod audio;
mod commands;
mod db;
mod injection;
mod keychain;
mod settings;
mod state;
mod transcription;

use state::AppState;
use tauri::{
    Emitter, Manager,
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

#[tokio::main]
async fn main() {
    let app_state = AppState::new().expect("Failed to initialize app state");
    *app_state.settings.lock().unwrap() = settings::load();

    tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .manage(app_state)
        .invoke_handler(tauri::generate_handler![
            commands::start_recording,
            commands::stop_and_process,
            commands::get_history,
            commands::delete_dictation,
            commands::get_settings,
            commands::update_settings,
            commands::set_groq_key,
            commands::get_groq_key_exists,
            commands::delete_groq_key,
            commands::get_installed_whisper_models,
            commands::download_whisper_model,
            commands::get_ollama_models,
            commands::check_ollama_available,
            commands::pull_ollama_model,
            commands::update_hotkey,
        ])
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let open = MenuItem::with_id(app, "open", "Open Settings", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit Typr", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open, &quit])?;

            TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .tooltip("Typr")
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "open" => {
                        if let Some(w) = app.get_webview_window("main") {
                            let _ = w.show();
                            let _ = w.set_focus();
                        }
                    }
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        if let Some(w) = app.get_webview_window("main") {
                            let _ = w.show();
                            let _ = w.set_focus();
                        }
                    }
                })
                .build(app)?;

            register_hotkey(app.handle());
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn register_hotkey(app: &tauri::AppHandle) {
    let shortcut = Shortcut::new(
        Some(Modifiers::CONTROL | Modifiers::SHIFT),
        Code::Space,
    );

    let app_clone = app.clone();
    app.global_shortcut()
        .on_shortcut(shortcut, move |_app, _shortcut, event| {
            let overlay = app_clone.get_webview_window("overlay");
            match event.state {
                ShortcutState::Pressed => {
                    if let Some(w) = &overlay {
                        let _ = w.show();
                        let _ = w.set_always_on_top(true);
                    }
                    let _ = app_clone.emit("hotkey-pressed", ());
                }
                ShortcutState::Released => {
                    let _ = app_clone.emit("hotkey-released", ());
                }
            }
        })
        .expect("Failed to register global shortcut");
}
