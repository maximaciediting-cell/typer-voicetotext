use crate::{
    ai_edit,
    db::{self, Dictation},
    injection,
    keychain,
    settings::{self, Settings, WhisperModel},
    state::AppState,
    transcription::{groq::GroqTranscriber, local::LocalTranscriber},
};
use tauri::{Emitter, Manager, State};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

// ── Recording ────────────────────────────────────────────────────────────────

#[tauri::command]
pub fn start_recording(state: State<AppState>) -> Result<(), String> {
    let focused = injection::get_focused_app();
    *state.focused_app.lock().unwrap() = focused;
    state.recorder.lock().unwrap().start().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn stop_and_process(
    state: State<'_, AppState>,
    app: tauri::AppHandle,
) -> Result<String, String> {
    let (samples, duration_ms) = state.recorder.lock().unwrap().stop();

    if samples.len() < 8000 {
        return Ok(String::new());
    }

    let cfg = state.settings.lock().unwrap().clone();

    let raw_text = match cfg.transcription_mode {
        settings::TranscriptionMode::Local => {
            let model_path = settings::data_dir()
                .join("models")
                .join(cfg.whisper_model.filename())
                .to_string_lossy()
                .to_string();
            LocalTranscriber::new(model_path)
                .transcribe(&samples)
                .map_err(|e| e.to_string())?
        }
        settings::TranscriptionMode::Cloud => {
            let key = keychain::get_groq_key().ok_or("No Groq API key set")?;
            GroqTranscriber::new(key)
                .transcribe(&samples)
                .await
                .map_err(|e| e.to_string())?
        }
    };

    let cleaned_text = if cfg.ai_editing_enabled {
        match ai_edit::edit(&raw_text, &cfg.ollama_model).await {
            Ok(t) => t,
            Err(_) => raw_text.clone(),
        }
    } else {
        raw_text.clone()
    };

    let focused_app = state.focused_app.lock().unwrap().clone();
    let inject_result = injection::inject(&cleaned_text, focused_app.as_deref());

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

    if let Err(e) = inject_result {
        let _ = app.emit("injection-failed", e.to_string());
    }

    Ok(cleaned_text)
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
pub fn set_groq_key(key: String) -> Result<(), String> {
    keychain::set_groq_key(&key).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_groq_key_exists() -> bool {
    keychain::get_groq_key().is_some()
}

#[tauri::command]
pub fn delete_groq_key() -> Result<(), String> {
    keychain::delete_groq_key().map_err(|e| e.to_string())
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

#[tauri::command]
pub async fn get_ollama_models() -> Result<Vec<String>, String> {
    #[derive(serde::Deserialize)]
    struct OllamaModel { name: String }
    #[derive(serde::Deserialize)]
    struct OllamaTagsResponse { models: Vec<OllamaModel> }

    let response = reqwest::Client::new()
        .get("http://localhost:11434/api/tags")
        .send()
        .await
        .map_err(|_| "Ollama is not running".to_string())?
        .json::<OllamaTagsResponse>()
        .await
        .map_err(|e| e.to_string())?;

    Ok(response.models.into_iter().map(|m| m.name).collect())
}

#[tauri::command]
pub async fn check_ollama_available() -> bool {
    ai_edit::is_available().await
}

// ── Ollama pull ───────────────────────────────────────────────────────────────

#[tauri::command]
pub async fn pull_ollama_model(model: String, app: tauri::AppHandle) -> Result<(), String> {
    let client = reqwest::Client::new();
    let mut response = client
        .post("http://localhost:11434/api/pull")
        .json(&serde_json::json!({ "name": model, "stream": true }))
        .send()
        .await
        .map_err(|_| "Ollama is not running".to_string())?;

    let mut buf = String::new();
    while let Some(chunk) = response.chunk().await.map_err(|e| e.to_string())? {
        buf.push_str(&String::from_utf8_lossy(&chunk));
        // process complete lines
        while let Some(pos) = buf.find('\n') {
            let line = buf[..pos].trim().to_string();
            buf = buf[pos + 1..].to_string();
            if line.is_empty() { continue; }
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&line) {
                let status = val["status"].as_str().unwrap_or("").to_string();
                let completed = val["completed"].as_u64().unwrap_or(0);
                let total = val["total"].as_u64().unwrap_or(0);
                let pct = if total > 0 { completed * 100 / total } else { 0 };
                let _ = app.emit("ollama-pull-progress", serde_json::json!({
                    "model": model,
                    "status": status,
                    "percent": pct,
                }));
            }
        }
    }
    let _ = app.emit("ollama-pull-done", &model);
    Ok(())
}

// ── Hotkey update ─────────────────────────────────────────────────────────────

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
    let shortcut = parse_shortcut(&hotkey)
        .ok_or_else(|| format!("Invalid hotkey: {hotkey}"))?;

    app.global_shortcut().unregister_all().map_err(|e| e.to_string())?;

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
        .map_err(|e| e.to_string())?;

    let mut cfg = state.settings.lock().unwrap();
    cfg.hotkey = hotkey;
    settings::save(&cfg).map_err(|e| e.to_string())
}
