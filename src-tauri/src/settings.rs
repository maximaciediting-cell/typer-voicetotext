use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum TranscriptionMode { Local, Cloud }

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum AiProvider { Groq, Ollama, BuiltIn }

impl Default for AiProvider {
    fn default() -> Self { AiProvider::BuiltIn }
}

fn default_ollama_model() -> String { "llama3.2:3b".to_string() }

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum WhisperModel { Tiny, Base, Small, Medium, Large }

impl WhisperModel {
    pub fn filename(&self) -> &str {
        match self {
            WhisperModel::Tiny   => "ggml-tiny.bin",
            WhisperModel::Base   => "ggml-base.bin",
            WhisperModel::Small  => "ggml-small.bin",
            WhisperModel::Medium => "ggml-medium.bin",
            WhisperModel::Large  => "ggml-large-v3.bin",
        }
    }

    pub fn download_url(&self) -> String {
        format!(
            "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/{}",
            self.filename()
        )
    }

    pub fn size_mb(&self) -> u32 {
        match self {
            WhisperModel::Tiny   => 75,
            WhisperModel::Base   => 142,
            WhisperModel::Small  => 466,
            WhisperModel::Medium => 1500,
            WhisperModel::Large  => 2900,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Settings {
    pub hotkey: String,
    pub transcription_mode: TranscriptionMode,
    pub whisper_model: WhisperModel,
    pub ai_editing_enabled: bool,
    #[serde(default)]
    pub microphone_id: Option<String>,
    #[serde(default)]
    pub ai_provider: AiProvider,
    #[serde(default = "default_ollama_model")]
    pub ollama_model: String,
    #[serde(default)]
    pub toggle_hotkey: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            hotkey: "ctrl+shift+space".to_string(),
            transcription_mode: TranscriptionMode::Local,
            whisper_model: WhisperModel::Base,
            ai_editing_enabled: true,
            microphone_id: None,
            ai_provider: AiProvider::BuiltIn,
            ollama_model: "llama3.2:3b".to_string(),
            toggle_hotkey: None,
        }
    }
}

pub fn data_dir() -> PathBuf {
    let dir = dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Typr");
    std::fs::create_dir_all(&dir).ok();
    dir
}

pub fn settings_path() -> PathBuf {
    data_dir().join("settings.json")
}

pub fn load() -> Settings {
    std::fs::read_to_string(settings_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save(settings: &Settings) -> anyhow::Result<()> {
    std::fs::write(settings_path(), serde_json::to_string_pretty(settings)?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_through_json() {
        let original = Settings::default();
        let json = serde_json::to_string(&original).unwrap();
        let restored: Settings = serde_json::from_str(&json).unwrap();
        assert_eq!(original, restored);
    }

    #[test]
    fn whisper_model_filenames_are_correct() {
        assert_eq!(WhisperModel::Base.filename(), "ggml-base.bin");
        assert_eq!(WhisperModel::Large.filename(), "ggml-large-v3.bin");
    }

    #[test]
    fn download_url_contains_filename() {
        let url = WhisperModel::Small.download_url();
        assert!(url.contains("ggml-small.bin"));
        assert!(url.starts_with("https://huggingface.co"));
    }
}
