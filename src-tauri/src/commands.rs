use crate::{
    ai_edit,
    db::{self, Dictation},
    injection,
    keychain,
    settings::{self, AiProvider, Settings, WhisperModel},
    state::AppState,
    transcription::{groq::GroqTranscriber, local::LocalTranscriber},
};
use tauri::{Emitter, Manager, State};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

fn get_cached_groq_key(state: &AppState) -> Result<String, String> {
    let cached = state.groq_key.lock().unwrap().clone();
    if let Some(key) = cached {
        return Ok(key);
    }
    let key = keychain::get_groq_key().ok_or("No Groq API key set")?;
    *state.groq_key.lock().unwrap() = Some(key.clone());
    Ok(key)
}

// ── Recording ────────────────────────────────────────────────────────────────

#[tauri::command]
pub fn start_recording(state: State<AppState>) -> Result<(), String> {
    let focused = injection::get_focused_app();
    *state.focused_app.lock().unwrap() = focused;
    let device_name = state.settings.lock().unwrap().microphone_id.clone();
    state.recorder.lock().unwrap()
        .start(device_name.as_deref())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_microphones() -> Vec<String> {
    use cpal::traits::{DeviceTrait, HostTrait};
    let host = cpal::default_host();
    host.input_devices()
        .map(|devices| devices.filter_map(|d| d.name().ok()).collect())
        .unwrap_or_default()
}

#[tauri::command]
pub async fn stop_and_process(
    state: State<'_, AppState>,
    app: tauri::AppHandle,
) -> Result<String, String> {
    // Clone the handle (cheap — just an Arc<SyncSender>) so we can drop
    // the Mutex lock before the blocking call to the audio thread.
    let recorder = state.recorder.lock().unwrap().clone();
    let (samples, duration_ms) = tokio::task::spawn_blocking(move || recorder.stop_blocking())
        .await
        .map_err(|e| e.to_string())?;

    if samples.len() < 8000 {
        if let Some(overlay) = app.get_webview_window("overlay") {
            let _ = overlay.hide();
        }
        return Ok(String::new());
    }

    let cfg = state.settings.lock().unwrap().clone();

    let raw_text = match cfg.transcription_mode {
        settings::TranscriptionMode::Local => {
            let model_path = settings::data_dir()
                .join("models")
                .join(cfg.whisper_model.filename());

            if !model_path.exists() {
                return Err(format!(
                    "Whisper model '{}' not found. Download it in the Models tab.",
                    cfg.whisper_model.filename()
                ));
            }

            let model_path_str = model_path.to_string_lossy().to_string();
            let samples_owned = samples.clone();
            tokio::task::spawn_blocking(move || {
                LocalTranscriber::new(model_path_str)
                    .transcribe(&samples_owned)
                    .map_err(|e| e.to_string())
            })
            .await
            .map_err(|e| e.to_string())??
        }
        settings::TranscriptionMode::Cloud => {
            let key = get_cached_groq_key(&state)?;
            GroqTranscriber::new(key)
                .transcribe(&samples)
                .await
                .map_err(|e| e.to_string())?
        }
    };

    let cleaned_text = if cfg.ai_editing_enabled {
        match cfg.ai_provider {
            AiProvider::BuiltIn => crate::smart_format::format(&raw_text),
            AiProvider::Ollama => {
                let model = cfg.ollama_model.clone();
                ai_edit::edit_ollama(&raw_text, &model).await.unwrap_or_else(|_| raw_text.clone())
            }
            AiProvider::Groq => {
                match get_cached_groq_key(&state) {
                    Ok(key) => ai_edit::edit(&raw_text, &key).await.unwrap_or_else(|_| raw_text.clone()),
                    Err(_) => raw_text.clone(),
                }
            }
        }
    } else {
        raw_text.clone()
    };

    let focused_app = state.focused_app.lock().unwrap().clone();

    // Hide overlay first so the target app can regain focus before we paste
    if let Some(overlay) = app.get_webview_window("overlay") {
        let _ = overlay.hide();
    }
    tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

    let inject_result = injection::inject(&cleaned_text, focused_app.as_deref());

    if let Err(e) = inject_result {
        let _ = app.emit("injection-failed", e.to_string());
    }

    let model_name = cfg.whisper_model.filename().to_string();
    {
        let conn = state.db.lock().unwrap();
        db::insert(
            &conn,
            &raw_text,
            &cleaned_text,
            focused_app.as_deref(),
            Some(duration_ms as i64),
            Some(&model_name),
        )
        .map_err(|e| e.to_string())?;
    }

    Ok(cleaned_text)
}

// ── Autostart ────────────────────────────────────────────────────────────────

#[tauri::command]
pub fn get_autostart(app: tauri::AppHandle) -> bool {
    use tauri_plugin_autostart::ManagerExt;
    app.autolaunch().is_enabled().unwrap_or(false)
}

#[tauri::command]
pub fn set_autostart(enabled: bool, app: tauri::AppHandle) -> Result<(), String> {
    use tauri_plugin_autostart::ManagerExt;
    if enabled {
        app.autolaunch().enable().map_err(|e| e.to_string())
    } else {
        app.autolaunch().disable().map_err(|e| e.to_string())
    }
}

// ── History ──────────────────────────────────────────────────────────────────

#[tauri::command]
pub fn get_history(state: State<AppState>) -> Result<Vec<Dictation>, String> {
    let conn = state.db.lock().unwrap();
    db::list(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_dictation(id: i64, state: State<AppState>) -> Result<(), String> {
    let conn = state.db.lock().unwrap();
    db::delete(&conn, id).map_err(|e| e.to_string())
}

// ── Settings ─────────────────────────────────────────────────────────────────

#[tauri::command]
pub fn get_settings(state: State<AppState>) -> Settings {
    state.settings.lock().unwrap().clone()
}

#[tauri::command]
pub fn update_settings(new: Settings, state: State<AppState>) -> Result<(), String> {
    settings::save(&new).map_err(|e| e.to_string())?;
    *state.settings.lock().unwrap() = new;
    Ok(())
}

// ── API Keys ─────────────────────────────────────────────────────────────────

#[tauri::command]
pub fn set_groq_key(key: String, state: State<AppState>) -> Result<(), String> {
    keychain::set_groq_key(&key).map_err(|e| e.to_string())?;
    *state.groq_key.lock().unwrap() = Some(key);
    Ok(())
}

#[tauri::command]
pub fn get_groq_key_exists(state: State<AppState>) -> bool {
    if state.groq_key.lock().unwrap().is_some() {
        return true;
    }
    let exists = keychain::get_groq_key().is_some();
    exists
}

#[tauri::command]
pub fn delete_groq_key(state: State<AppState>) -> Result<(), String> {
    keychain::delete_groq_key().map_err(|e| e.to_string())?;
    *state.groq_key.lock().unwrap() = None;
    Ok(())
}

// ── Models ───────────────────────────────────────────────────────────────────

#[tauri::command]
pub fn get_installed_whisper_models() -> Vec<String> {
    let models_dir = settings::data_dir().join("models");
    std::fs::read_dir(&models_dir)
        .ok()
        .map(|entries| {
            entries
                .filter_map(|e| e.ok())
                .filter_map(|e| e.file_name().to_str().map(|s| s.to_string()))
                .filter(|name| name.ends_with(".bin"))
                .collect()
        })
        .unwrap_or_default()
}

#[tauri::command]
pub async fn download_whisper_model(
    model: WhisperModel,
    app: tauri::AppHandle,
) -> Result<(), String> {
    use reqwest::Client;
    let url = model.download_url();
    let dest = settings::data_dir()
        .join("models")
        .join(model.filename());
    std::fs::create_dir_all(dest.parent().unwrap()).map_err(|e| e.to_string())?;

    let client = Client::new();
    let mut response = client.get(&url).send().await.map_err(|e| e.to_string())?;

    let total = response.content_length().unwrap_or(0);
    let mut downloaded: u64 = 0;
    let mut file_bytes = Vec::new();

    while let Some(chunk) = response.chunk().await.map_err(|e| e.to_string())? {
        downloaded += chunk.len() as u64;
        file_bytes.extend_from_slice(&chunk);
        let pct = if total > 0 { downloaded * 100 / total } else { 0 };
        let _ = app.emit("model-download-progress", serde_json::json!({
            "model": model.filename(),
            "percent": pct,
        }));
    }

    std::fs::write(&dest, &file_bytes).map_err(|e| e.to_string())?;
    let _ = app.emit("model-download-done", model.filename());
    Ok(())
}

// ── Accessibility ─────────────────────────────────────────────────────────────

#[tauri::command]
pub fn check_accessibility() -> bool {
    injection::is_accessibility_trusted()
}

#[tauri::command]
pub fn open_accessibility_settings() {
    injection::open_accessibility_settings();
}

// ── Hotkey update ─────────────────────────────────────────────────────────────

/// Shared hotkey event handler — used by both register_hotkey and update_hotkey.
pub fn handle_hotkey_event(
    app: &tauri::AppHandle,
    overlay: &Option<tauri::WebviewWindow>,
    event_state: ShortcutState,
) {
    use std::time::Instant;

    match event_state {
        ShortcutState::Pressed => {
            let toggle_rec = *app.state::<AppState>().toggle_recording.lock().unwrap();
            let hold_rec   = *app.state::<AppState>().hold_recording.lock().unwrap();

            if toggle_rec {
                // Currently recording in toggle mode — stop
                *app.state::<AppState>().toggle_recording.lock().unwrap() = false;
                let _ = app.emit("hotkey-released", ());
                return;
            }

            if hold_rec {
                // Key repeat while holding — ignore
                return;
            }

            // Not recording: check double-press to decide toggle vs hold
            let now = Instant::now();
            let is_double = {
                let s = app.state::<AppState>();
                let mut last = s.last_hotkey_press.lock().unwrap();
                let double = last.map_or(false, |t| t.elapsed().as_millis() < 400);
                *last = Some(now);
                double
            };

            if is_double {
                start_toggle_recording(app, overlay);
            } else {
                let focused = injection::get_focused_app();
                *app.state::<AppState>().focused_app.lock().unwrap() = focused;
                *app.state::<AppState>().hold_recording.lock().unwrap() = true;
                if let Some(w) = overlay {
                    position_overlay(app, w);
                    let _ = w.set_always_on_top(true);
                    let _ = w.show();
                }
                let _ = app.emit("hotkey-pressed", ());
            }
        }
        ShortcutState::Released => {
            let hold_rec = *app.state::<AppState>().hold_recording.lock().unwrap();
            if hold_rec {
                *app.state::<AppState>().hold_recording.lock().unwrap() = false;
                let _ = app.emit("hotkey-released", ());
            }
            // If toggle mode: ignore release
        }
    }
}

pub fn parse_shortcut_pub(s: &str) -> Option<Shortcut> {
    parse_shortcut(s)
}

pub fn position_overlay(app: &tauri::AppHandle, w: &tauri::WebviewWindow) {
    let monitors = match app.available_monitors() {
        Ok(m) if !m.is_empty() => m,
        _ => return,
    };

    // Use app-level cursor position (reliable even when window is hidden)
    let cursor = app.cursor_position().ok();
    let idx = cursor
        .and_then(|pos| {
            monitors.iter().position(|m| {
                let mp = m.position();
                let ms = m.size();
                pos.x >= mp.x as f64
                    && pos.x < mp.x as f64 + ms.width as f64
                    && pos.y >= mp.y as f64
                    && pos.y < mp.y as f64 + ms.height as f64
            })
        })
        .unwrap_or(0);

    let monitor = &monitors[idx];
    let size = monitor.size();
    let pos = monitor.position();
    let scale = monitor.scale_factor();
    let win_w = (80.0 * scale) as u32;
    let win_h = (32.0 * scale) as u32;
    let margin = (28.0 * scale) as i32;
    let x = pos.x + (size.width as i32 - win_w as i32) / 2;
    let y = pos.y + size.height as i32 - win_h as i32 - margin;
    let _ = w.set_position(tauri::PhysicalPosition::new(x, y));
}

fn start_toggle_recording(app: &tauri::AppHandle, overlay: &Option<tauri::WebviewWindow>) {
    let focused = injection::get_focused_app();
    *app.state::<AppState>().focused_app.lock().unwrap() = focused;
    *app.state::<AppState>().toggle_recording.lock().unwrap() = true;
    if let Some(w) = overlay {
        position_overlay(app, w);
        let _ = w.set_always_on_top(true);
        let _ = w.show();
    }
    let _ = app.emit("hotkey-pressed", ());
}

pub fn handle_toggle_hotkey_event(app: &tauri::AppHandle, overlay: &Option<tauri::WebviewWindow>) {
    // Ignore if currently in hold mode
    if *app.state::<AppState>().hold_recording.lock().unwrap() { return; }

    let toggle_rec = *app.state::<AppState>().toggle_recording.lock().unwrap();
    if toggle_rec {
        *app.state::<AppState>().toggle_recording.lock().unwrap() = false;
        let _ = app.emit("hotkey-released", ());
    } else {
        start_toggle_recording(app, overlay);
    }
}

pub fn re_register_shortcuts(app: &tauri::AppHandle) {
    let cfg = app.state::<AppState>().settings.lock().unwrap().clone();
    let _ = app.global_shortcut().unregister_all();

    let main = parse_shortcut(&cfg.hotkey)
        .unwrap_or_else(|| Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::Space));
    let app1 = app.clone();
    let _ = app.global_shortcut().on_shortcut(main, move |_app, _shortcut, event| {
        let overlay = app1.get_webview_window("overlay");
        handle_hotkey_event(&app1, &overlay, event.state);
    });

    if let Some(ref toggle_str) = cfg.toggle_hotkey {
        if let Some(toggle) = parse_shortcut(toggle_str) {
            let app2 = app.clone();
            let _ = app.global_shortcut().on_shortcut(toggle, move |_app, _shortcut, event| {
                if event.state == ShortcutState::Pressed {
                    let overlay = app2.get_webview_window("overlay");
                    handle_toggle_hotkey_event(&app2, &overlay);
                }
            });
        }
    }
}

fn parse_shortcut(s: &str) -> Option<Shortcut> {
    let lower = s.to_lowercase();
    let parts: Vec<&str> = lower.split('+').collect();
    let key_str = parts.last()?;
    let mod_strs = &parts[..parts.len() - 1];

    let mut mods = Modifiers::empty();
    for m in mod_strs {
        match *m {
            "ctrl" | "control" => mods |= Modifiers::CONTROL,
            "shift" => mods |= Modifiers::SHIFT,
            "alt" => mods |= Modifiers::ALT,
            "meta" | "cmd" | "command" | "super" => mods |= Modifiers::META,
            _ => return None,
        }
    }

    let code = match *key_str {
        "space" => Code::Space, "enter" => Code::Enter, "backspace" => Code::Backspace,
        "tab" => Code::Tab, "escape" | "esc" => Code::Escape, "delete" => Code::Delete,
        "f1" => Code::F1, "f2" => Code::F2, "f3" => Code::F3, "f4" => Code::F4,
        "f5" => Code::F5, "f6" => Code::F6, "f7" => Code::F7, "f8" => Code::F8,
        "f9" => Code::F9, "f10" => Code::F10, "f11" => Code::F11, "f12" => Code::F12,
        "a" => Code::KeyA, "b" => Code::KeyB, "c" => Code::KeyC, "d" => Code::KeyD,
        "e" => Code::KeyE, "f" => Code::KeyF, "g" => Code::KeyG, "h" => Code::KeyH,
        "i" => Code::KeyI, "j" => Code::KeyJ, "k" => Code::KeyK, "l" => Code::KeyL,
        "m" => Code::KeyM, "n" => Code::KeyN, "o" => Code::KeyO, "p" => Code::KeyP,
        "q" => Code::KeyQ, "r" => Code::KeyR, "s" => Code::KeyS, "t" => Code::KeyT,
        "u" => Code::KeyU, "v" => Code::KeyV, "w" => Code::KeyW, "x" => Code::KeyX,
        "y" => Code::KeyY, "z" => Code::KeyZ,
        "0" => Code::Digit0, "1" => Code::Digit1, "2" => Code::Digit2,
        "3" => Code::Digit3, "4" => Code::Digit4, "5" => Code::Digit5,
        "6" => Code::Digit6, "7" => Code::Digit7, "8" => Code::Digit8,
        "9" => Code::Digit9,
        _ => return None,
    };

    Some(Shortcut::new(if mods.is_empty() { None } else { Some(mods) }, code))
}

#[tauri::command]
pub fn update_hotkey(hotkey: String, app: tauri::AppHandle, state: State<AppState>) -> Result<(), String> {
    parse_shortcut(&hotkey).ok_or_else(|| format!("Invalid hotkey: {hotkey}"))?;
    {
        let mut cfg = state.settings.lock().unwrap();
        cfg.hotkey = hotkey;
        settings::save(&cfg).map_err(|e| e.to_string())?;
    }
    re_register_shortcuts(&app);
    Ok(())
}

#[tauri::command]
pub fn update_toggle_hotkey(hotkey: Option<String>, app: tauri::AppHandle, state: State<AppState>) -> Result<(), String> {
    if let Some(ref h) = hotkey {
        parse_shortcut(h).ok_or_else(|| format!("Invalid hotkey: {h}"))?;
    }
    {
        let mut cfg = state.settings.lock().unwrap();
        cfg.toggle_hotkey = hotkey;
        settings::save(&cfg).map_err(|e| e.to_string())?;
    }
    re_register_shortcuts(&app);
    Ok(())
}
