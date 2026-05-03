#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ai_edit;
mod audio;
mod commands;
mod db;
mod injection;
mod keychain;
mod settings;
mod smart_format;
mod state;
mod transcription;

use state::AppState;
use tauri::{
    Manager,
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};

#[tokio::main]
async fn main() {
    let app_state = AppState::new().expect("Failed to initialize app state");
    *app_state.settings.lock().unwrap() = settings::load();

    tauri::Builder::default()
        .plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, None))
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
            commands::update_hotkey,
            commands::update_toggle_hotkey,
            commands::get_autostart,
            commands::set_autostart,
            commands::get_microphones,
            commands::check_accessibility,
            commands::open_accessibility_settings,
        ])
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let open = MenuItem::with_id(app, "open", "Open Settings", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit Typr", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open, &quit])?;

            let tray_icon = tauri::image::Image::from_path(
                app.path().resource_dir().unwrap().join("icons/tray.png")
            ).unwrap_or_else(|_| app.default_window_icon().unwrap().clone());

            TrayIconBuilder::new()
                .icon(tray_icon)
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

            commands::re_register_shortcuts(app.handle());
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

