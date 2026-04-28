use crate::{
    ai_edit,
    db::{self, Dictation},
    injection,
    keychain,
    settings::{self, Settings, WhisperModel},
    state::AppState,
    transcription::{groq::GroqTranscriber, local::LocalTranscriber},
};
use tauri::{Emitter, State};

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
