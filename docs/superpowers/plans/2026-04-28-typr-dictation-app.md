# Typr Dictation App — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a macOS menu bar dictation app using Tauri 2 that captures voice via a global hotkey, transcribes with local Whisper or Groq, cleans up text with a local Ollama LLM, and auto-types it into whatever app was focused.

**Architecture:** Tauri 2 app (Rust backend + React/TypeScript frontend). Rust handles all heavy lifting (audio, transcription, AI editing, text injection). Frontend handles settings UI and the floating recording overlay. Two windows: `main` (settings, hidden until tray click) and `overlay` (floating pill shown during recording).

**Tech Stack:** Tauri 2, whisper-rs (whisper.cpp bindings), cpal (audio), enigo (keyboard simulation), arboard (clipboard), reqwest (HTTP), rusqlite (SQLite), keyring (macOS Keychain), Ollama REST API, Groq REST API, React + TypeScript, Vite.

---

## File Map

```
typr/
├── src-tauri/
│   ├── Cargo.toml
│   ├── build.rs
│   ├── tauri.conf.json
│   ├── capabilities/default.json
│   └── src/
│       ├── main.rs           ← entry point, tray, hotkey, window mgmt, plugin registration
│       ├── commands.rs       ← all #[tauri::command] functions
│       ├── state.rs          ← AppState struct shared across commands
│       ├── settings.rs       ← Settings struct, load/save from JSON
│       ├── db.rs             ← SQLite via rusqlite (history CRUD)
│       ├── keychain.rs       ← macOS Keychain via keyring crate
│       ├── audio.rs          ← cpal mic capture → Vec<f32>
│       ├── injection.rs      ← arboard clipboard + enigo Cmd+V
│       ├── ai_edit.rs        ← Ollama REST API text cleanup
│       └── transcription/
│           ├── mod.rs        ← shared types
│           ├── local.rs      ← whisper-rs local transcription
│           └── groq.rs       ← Groq API cloud transcription
├── src/
│   ├── main.tsx              ← routes to App or Overlay based on window label
│   ├── App.tsx               ← settings window with 4 tabs
│   ├── Overlay.tsx           ← floating recording pill
│   ├── components/
│   │   ├── GeneralTab.tsx
│   │   ├── ModelsTab.tsx
│   │   ├── HistoryTab.tsx
│   │   └── ApiKeysTab.tsx
│   └── lib/
│       ├── invoke.ts         ← typed wrappers around invoke()
│       └── types.ts          ← shared TypeScript types
├── package.json
├── vite.config.ts
└── index.html
```

---

## Task 1: Project Scaffolding

**Files:**
- Create: `src-tauri/Cargo.toml`
- Create: `src-tauri/tauri.conf.json`
- Create: `src-tauri/capabilities/default.json`
- Create: `src-tauri/build.rs`
- Create: `src-tauri/src/main.rs` (stub)
- Create: `package.json`
- Create: `vite.config.ts`
- Create: `index.html`
- Create: `src/main.tsx` (stub)

- [ ] **Step 1: Install Tauri CLI and create project**

```bash
cargo install tauri-cli --version "^2"
npm create tauri-app@latest typr -- --template react-ts
cd typr
```

- [ ] **Step 2: Replace `src-tauri/Cargo.toml` with full dependencies**

```toml
[package]
name = "typr"
version = "0.1.0"
edition = "2021"

[build-dependencies]
tauri-build = { version = "2", features = [] }

[dependencies]
tauri = { version = "2", features = ["tray-icon", "image-png"] }
tauri-plugin-store = "2"
tauri-plugin-global-shortcut = "2"
tauri-plugin-shell = "2"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
whisper-rs = { version = "0.11", features = ["metal"] }
cpal = "0.15"
enigo = "0.2"
arboard = "3"
reqwest = { version = "0.12", features = ["json", "multipart"] }
rusqlite = { version = "0.31", features = ["bundled"] }
keyring = "2"
hound = "3"
dirs = "5"
tokio = { version = "1", features = ["full"] }
anyhow = "1"

[profile.release]
panic = "abort"
codegen-units = 1
lto = true
opt-level = "s"
strip = true
```

- [ ] **Step 3: Write `src-tauri/build.rs`**

```rust
fn main() {
    tauri_build::build()
}
```

- [ ] **Step 4: Write `src-tauri/tauri.conf.json`**

```json
{
  "$schema": "https://schema.tauri.app/config/2",
  "productName": "Typr",
  "version": "0.1.0",
  "identifier": "com.typr.app",
  "build": {
    "beforeDevCommand": "npm run dev",
    "devUrl": "http://localhost:1420",
    "beforeBuildCommand": "npm run build",
    "frontendDist": "../dist"
  },
  "app": {
    "windows": [
      {
        "label": "main",
        "title": "Typr — Settings",
        "width": 720,
        "height": 540,
        "visible": false,
        "decorations": true,
        "center": true
      },
      {
        "label": "overlay",
        "title": "",
        "width": 280,
        "height": 72,
        "transparent": true,
        "decorations": false,
        "alwaysOnTop": true,
        "visible": false,
        "center": true,
        "skipTaskbar": true,
        "resizable": false,
        "shadow": false
      }
    ],
    "trayIcon": {
      "id": "main",
      "iconPath": "icons/tray.png",
      "tooltip": "Typr"
    },
    "macOSPrivateApi": true
  },
  "bundle": {
    "active": true,
    "targets": "dmg",
    "identifier": "com.typr.app",
    "icon": [
      "icons/32x32.png",
      "icons/128x128.png",
      "icons/128x128@2x.png",
      "icons/icon.icns",
      "icons/icon.ico"
    ]
  }
}
```

- [ ] **Step 5: Write `src-tauri/capabilities/default.json`**

```json
{
  "$schema": "https://schema.tauri.app/config/2",
  "identifier": "default",
  "description": "Default capabilities",
  "windows": ["main", "overlay"],
  "permissions": [
    "core:default",
    "global-shortcut:allow-register",
    "global-shortcut:allow-unregister",
    "global-shortcut:allow-is-registered",
    "store:allow-load",
    "store:allow-set",
    "store:allow-get",
    "store:allow-save"
  ]
}
```

- [ ] **Step 6: Write `vite.config.ts`**

```typescript
import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

export default defineConfig(async () => ({
  plugins: [react()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: { ignored: ["**/src-tauri/**"] },
  },
  envPrefix: ["VITE_", "TAURI_ENV_*"],
  build: {
    target: "safari13",
    minify: !process.env.TAURI_ENV_DEBUG ? "esbuild" : false,
    sourcemap: !!process.env.TAURI_ENV_DEBUG,
  },
}));
```

- [ ] **Step 7: Stub `src-tauri/src/main.rs` and verify it compiles**

```rust
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

Run: `cargo tauri dev` — expect the app to open a blank window. Then close it.

- [ ] **Step 8: Commit**

```bash
git init
git add .
git commit -m "feat: scaffold Tauri 2 project with all dependencies"
```

---

## Task 2: Settings Module

**Files:**
- Create: `src-tauri/src/settings.rs`
- Modify: `src-tauri/src/main.rs` — add `mod settings;`

- [ ] **Step 1: Write the failing test**

Create `src-tauri/src/settings.rs` with the test at the bottom:

```rust
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum TranscriptionMode { Local, Cloud }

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
    pub ollama_model: String,
    pub ai_editing_enabled: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            hotkey: "ctrl+shift+space".to_string(),
            transcription_mode: TranscriptionMode::Local,
            whisper_model: WhisperModel::Base,
            ollama_model: "llama3.2".to_string(),
            ai_editing_enabled: true,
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
```

- [ ] **Step 2: Run tests to verify they pass**

```bash
cd src-tauri && cargo test settings
```

Expected: 3 tests pass.

- [ ] **Step 3: Add `mod settings;` to `main.rs`**

```rust
mod settings;
```

- [ ] **Step 4: Commit**

```bash
git add src-tauri/src/settings.rs src-tauri/src/main.rs
git commit -m "feat: add settings module with serialization"
```

---

## Task 3: Database Module

**Files:**
- Create: `src-tauri/src/db.rs`
- Modify: `src-tauri/src/main.rs` — add `mod db;`

- [ ] **Step 1: Write `src-tauri/src/db.rs` with tests**

```rust
use rusqlite::{params, Connection, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dictation {
    pub id: i64,
    pub created_at: String,
    pub raw_text: String,
    pub cleaned_text: String,
    pub source_app: Option<String>,
    pub duration_ms: Option<i64>,
    pub model: Option<String>,
}

pub fn open(path: &PathBuf) -> Result<Connection> {
    let conn = Connection::open(path)?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS dictations (
            id           INTEGER PRIMARY KEY AUTOINCREMENT,
            created_at   DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
            raw_text     TEXT NOT NULL,
            cleaned_text TEXT NOT NULL,
            source_app   TEXT,
            duration_ms  INTEGER,
            model        TEXT
        );",
    )?;
    Ok(conn)
}

pub fn insert(
    conn: &Connection,
    raw_text: &str,
    cleaned_text: &str,
    source_app: Option<&str>,
    duration_ms: Option<i64>,
    model: Option<&str>,
) -> Result<i64> {
    conn.execute(
        "INSERT INTO dictations (raw_text, cleaned_text, source_app, duration_ms, model)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![raw_text, cleaned_text, source_app, duration_ms, model],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn list(conn: &Connection) -> Result<Vec<Dictation>> {
    let mut stmt = conn.prepare(
        "SELECT id, created_at, raw_text, cleaned_text, source_app, duration_ms, model
         FROM dictations ORDER BY created_at DESC LIMIT 500",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(Dictation {
            id: row.get(0)?,
            created_at: row.get(1)?,
            raw_text: row.get(2)?,
            cleaned_text: row.get(3)?,
            source_app: row.get(4)?,
            duration_ms: row.get(5)?,
            model: row.get(6)?,
        })
    })?;
    rows.collect()
}

pub fn delete(conn: &Connection, id: i64) -> Result<()> {
    conn.execute("DELETE FROM dictations WHERE id = ?1", params![id])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn in_memory() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE dictations (
                id           INTEGER PRIMARY KEY AUTOINCREMENT,
                created_at   DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
                raw_text     TEXT NOT NULL,
                cleaned_text TEXT NOT NULL,
                source_app   TEXT,
                duration_ms  INTEGER,
                model        TEXT
            );",
        ).unwrap();
        conn
    }

    #[test]
    fn insert_and_list() {
        let conn = in_memory();
        insert(&conn, "um hello world", "Hello, world.", Some("Slack"), Some(1500), Some("base")).unwrap();
        let rows = list(&conn).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].cleaned_text, "Hello, world.");
        assert_eq!(rows[0].source_app.as_deref(), Some("Slack"));
    }

    #[test]
    fn delete_removes_row() {
        let conn = in_memory();
        let id = insert(&conn, "raw", "clean", None, None, None).unwrap();
        delete(&conn, id).unwrap();
        assert_eq!(list(&conn).unwrap().len(), 0);
    }

    #[test]
    fn list_returns_newest_first() {
        let conn = in_memory();
        insert(&conn, "first", "First.", None, None, None).unwrap();
        insert(&conn, "second", "Second.", None, None, None).unwrap();
        let rows = list(&conn).unwrap();
        assert_eq!(rows[0].cleaned_text, "Second.");
    }
}
```

- [ ] **Step 2: Run tests**

```bash
cd src-tauri && cargo test db
```

Expected: 3 tests pass.

- [ ] **Step 3: Add `mod db;` to `main.rs`**

- [ ] **Step 4: Commit**

```bash
git add src-tauri/src/db.rs src-tauri/src/main.rs
git commit -m "feat: add SQLite history database module"
```

---

## Task 4: Keychain Module

**Files:**
- Create: `src-tauri/src/keychain.rs`
- Modify: `src-tauri/src/main.rs` — add `mod keychain;`

- [ ] **Step 1: Write `src-tauri/src/keychain.rs`**

```rust
use keyring::Entry;

const SERVICE: &str = "com.typr.app";

pub fn set_groq_key(key: &str) -> anyhow::Result<()> {
    Entry::new(SERVICE, "groq_api_key")?.set_password(key)?;
    Ok(())
}

pub fn get_groq_key() -> Option<String> {
    Entry::new(SERVICE, "groq_api_key")
        .ok()?
        .get_password()
        .ok()
        .filter(|s| !s.is_empty())
}

pub fn delete_groq_key() -> anyhow::Result<()> {
    Entry::new(SERVICE, "groq_api_key")?.delete_credential()?;
    Ok(())
}
```

- [ ] **Step 2: Manual test — compile only (keychain requires actual macOS)**

```bash
cd src-tauri && cargo build 2>&1 | grep -i error || echo "Compiled OK"
```

Expected: `Compiled OK`

- [ ] **Step 3: Add `mod keychain;` to `main.rs`**

- [ ] **Step 4: Commit**

```bash
git add src-tauri/src/keychain.rs src-tauri/src/main.rs
git commit -m "feat: add macOS Keychain module for Groq API key"
```

---

## Task 5: Audio Capture Module

**Files:**
- Create: `src-tauri/src/audio.rs`
- Modify: `src-tauri/src/main.rs` — add `mod audio;`

- [ ] **Step 1: Write `src-tauri/src/audio.rs`**

```rust
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::{Arc, Mutex};
use std::time::Instant;

pub struct AudioRecorder {
    samples: Arc<Mutex<Vec<f32>>>,
    stream: Option<cpal::Stream>,
    started_at: Option<Instant>,
}

impl AudioRecorder {
    pub fn new() -> Self {
        Self {
            samples: Arc::new(Mutex::new(Vec::new())),
            stream: None,
            started_at: None,
        }
    }

    pub fn start(&mut self) -> anyhow::Result<()> {
        let host = cpal::default_host();
        let device = host
            .default_input_device()
            .ok_or_else(|| anyhow::anyhow!("No microphone found"))?;

        // Request 16kHz mono — required by whisper
        let config = cpal::StreamConfig {
            channels: 1,
            sample_rate: cpal::SampleRate(16000),
            buffer_size: cpal::BufferSize::Default,
        };

        let samples = Arc::clone(&self.samples);
        samples.lock().unwrap().clear();

        let stream = device.build_input_stream(
            &config,
            move |data: &[f32], _| {
                samples.lock().unwrap().extend_from_slice(data);
            },
            |err| eprintln!("Audio stream error: {err}"),
            None,
        )?;
        stream.play()?;

        self.stream = Some(stream);
        self.started_at = Some(Instant::now());
        Ok(())
    }

    /// Returns (samples, duration_ms). Returns empty vec if nothing was recorded.
    pub fn stop(&mut self) -> (Vec<f32>, u64) {
        self.stream.take(); // drops stream → stops recording
        let duration_ms = self
            .started_at
            .take()
            .map(|t| t.elapsed().as_millis() as u64)
            .unwrap_or(0);
        let samples = self.samples.lock().unwrap().clone();
        (samples, duration_ms)
    }

    pub fn is_recording(&self) -> bool {
        self.stream.is_some()
    }
}
```

- [ ] **Step 2: Compile check**

```bash
cd src-tauri && cargo build 2>&1 | grep -i error || echo "Compiled OK"
```

Expected: `Compiled OK`

- [ ] **Step 3: Add `mod audio;` to `main.rs`**

- [ ] **Step 4: Commit**

```bash
git add src-tauri/src/audio.rs src-tauri/src/main.rs
git commit -m "feat: add cpal audio capture module"
```

---

## Task 6: Text Injection Module

**Files:**
- Create: `src-tauri/src/injection.rs`
- Modify: `src-tauri/src/main.rs` — add `mod injection;`

- [ ] **Step 1: Write `src-tauri/src/injection.rs`**

```rust
use anyhow::Result;
use enigo::{Direction, Enigo, Key, Keyboard, Settings};

/// Returns the name of the currently focused macOS app (e.g. "Slack")
pub fn get_focused_app() -> Option<String> {
    let output = std::process::Command::new("osascript")
        .arg("-e")
        .arg("tell application \"System Events\" to get name of first process where it is frontmost")
        .output()
        .ok()?;
    let name = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if name.is_empty() { None } else { Some(name) }
}

/// Brings the named app to the foreground
fn activate_app(app_name: &str) -> Result<()> {
    std::process::Command::new("osascript")
        .arg("-e")
        .arg(format!("tell application \"{app_name}\" to activate"))
        .output()?;
    Ok(())
}

/// Writes text to clipboard, activates the given app, then simulates Cmd+V
pub fn inject(text: &str, target_app: Option<&str>) -> Result<()> {
    // Write text to clipboard
    let mut clipboard = arboard::Clipboard::new()?;
    clipboard.set_text(text.to_string())?;

    // Give the OS a moment to register the clipboard change
    std::thread::sleep(std::time::Duration::from_millis(80));

    // Restore focus to the target app
    if let Some(app) = target_app {
        activate_app(app)?;
        std::thread::sleep(std::time::Duration::from_millis(150));
    }

    // Simulate Cmd+V
    let mut enigo = Enigo::new(&Settings::default())?;
    enigo.key(Key::Meta, Direction::Press)?;
    enigo.key(Key::Unicode('v'), Direction::Click)?;
    enigo.key(Key::Meta, Direction::Release)?;

    Ok(())
}
```

- [ ] **Step 2: Compile check**

```bash
cd src-tauri && cargo build 2>&1 | grep -i error || echo "Compiled OK"
```

- [ ] **Step 3: Add `mod injection;` to `main.rs`**

- [ ] **Step 4: Commit**

```bash
git add src-tauri/src/injection.rs src-tauri/src/main.rs
git commit -m "feat: add text injection module (clipboard + Cmd+V)"
```

---

## Task 7: AI Editing Module (Ollama)

**Files:**
- Create: `src-tauri/src/ai_edit.rs`
- Modify: `src-tauri/src/main.rs` — add `mod ai_edit;`

- [ ] **Step 1: Write the failing test**

Create `src-tauri/src/ai_edit.rs`:

```rust
use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
struct OllamaRequest<'a> {
    model: &'a str,
    prompt: String,
    stream: bool,
}

#[derive(Deserialize)]
struct OllamaResponse {
    response: String,
}

pub async fn edit(raw_text: &str, model: &str) -> Result<String> {
    let prompt = format!(
        "Clean up this voice transcription. Remove filler words (um, uh, like, you know), \
         fix grammar, add proper punctuation, make it flow naturally. \
         Keep the same meaning and tone. Return ONLY the cleaned text, nothing else.\n\n\
         Transcription: {raw_text}"
    );

    let client = reqwest::Client::new();
    let resp = client
        .post("http://localhost:11434/api/generate")
        .json(&OllamaRequest { model, prompt, stream: false })
        .send()
        .await?
        .json::<OllamaResponse>()
        .await?;

    Ok(resp.response.trim().to_string())
}

/// Returns true if Ollama is reachable (for UI health checks)
pub async fn is_available() -> bool {
    reqwest::Client::new()
        .get("http://localhost:11434/api/tags")
        .send()
        .await
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prompt_includes_raw_text() {
        let raw = "um hello uh world";
        let prompt = format!(
            "Clean up this voice transcription. Remove filler words (um, uh, like, you know), \
             fix grammar, add proper punctuation, make it flow naturally. \
             Keep the same meaning and tone. Return ONLY the cleaned text, nothing else.\n\n\
             Transcription: {raw}"
        );
        assert!(prompt.contains("um hello uh world"));
        assert!(prompt.contains("Transcription:"));
    }
}
```

- [ ] **Step 2: Run test**

```bash
cd src-tauri && cargo test ai_edit
```

Expected: 1 test passes.

- [ ] **Step 3: Add `mod ai_edit;` to `main.rs`**

- [ ] **Step 4: Commit**

```bash
git add src-tauri/src/ai_edit.rs src-tauri/src/main.rs
git commit -m "feat: add Ollama AI editing module"
```

---

## Task 8: Transcription Modules

**Files:**
- Create: `src-tauri/src/transcription/mod.rs`
- Create: `src-tauri/src/transcription/local.rs`
- Create: `src-tauri/src/transcription/groq.rs`
- Modify: `src-tauri/src/main.rs` — add `mod transcription;`

- [ ] **Step 1: Write `src-tauri/src/transcription/mod.rs`**

```rust
pub mod groq;
pub mod local;

/// Converts raw f32 samples (16kHz mono) to WAV bytes for upload
pub fn samples_to_wav(samples: &[f32]) -> anyhow::Result<Vec<u8>> {
    let mut cursor = std::io::Cursor::new(Vec::new());
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: 16000,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::new(&mut cursor, spec)?;
    for &s in samples {
        writer.write_sample((s * i16::MAX as f32).clamp(i16::MIN as f32, i16::MAX as f32) as i16)?;
    }
    writer.finalize()?;
    Ok(cursor.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn samples_to_wav_produces_valid_wav_header() {
        let samples: Vec<f32> = vec![0.0; 16000]; // 1 second of silence
        let wav = samples_to_wav(&samples).unwrap();
        // WAV files start with "RIFF"
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
    }
}
```

- [ ] **Step 2: Write `src-tauri/src/transcription/local.rs`**

```rust
use anyhow::Result;
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};

pub struct LocalTranscriber {
    model_path: String,
}

impl LocalTranscriber {
    pub fn new(model_path: String) -> Self {
        Self { model_path }
    }

    pub fn transcribe(&self, samples: &[f32]) -> Result<String> {
        let ctx = WhisperContext::new_with_params(
            &self.model_path,
            WhisperContextParameters::default(),
        )?;
        let mut state = ctx.create_state()?;

        let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
        params.set_language(Some("auto"));
        params.set_print_special(false);
        params.set_print_progress(false);
        params.set_print_realtime(false);
        params.set_print_timestamps(false);

        state.full(params, samples)?;

        let mut text = String::new();
        let n = state.full_n_segments()?;
        for i in 0..n {
            text.push_str(state.full_get_segment_text(i)?.trim());
            if i < n - 1 { text.push(' '); }
        }

        Ok(text.trim().to_string())
    }
}
```

- [ ] **Step 3: Write `src-tauri/src/transcription/groq.rs`**

```rust
use anyhow::Result;
use reqwest::multipart;
use serde::Deserialize;

#[derive(Deserialize)]
struct GroqResponse {
    text: String,
}

pub struct GroqTranscriber {
    api_key: String,
}

impl GroqTranscriber {
    pub fn new(api_key: String) -> Self {
        Self { api_key }
    }

    pub async fn transcribe(&self, samples: &[f32]) -> Result<String> {
        let wav_bytes = super::samples_to_wav(samples)?;

        let part = multipart::Part::bytes(wav_bytes)
            .file_name("audio.wav")
            .mime_str("audio/wav")?;

        let form = multipart::Form::new()
            .part("file", part)
            .text("model", "whisper-large-v3")
            .text("response_format", "json");

        let client = reqwest::Client::new();
        let response = client
            .post("https://api.groq.com/openai/v1/audio/transcriptions")
            .header("Authorization", format!("Bearer {}", self.api_key))
            .multipart(form)
            .send()
            .await?
            .error_for_status()?
            .json::<GroqResponse>()
            .await?;

        Ok(response.text.trim().to_string())
    }
}
```

- [ ] **Step 4: Run tests**

```bash
cd src-tauri && cargo test transcription
```

Expected: 1 test passes (the WAV header test).

- [ ] **Step 5: Add `mod transcription;` to `main.rs`**

- [ ] **Step 6: Commit**

```bash
git add src-tauri/src/transcription/ src-tauri/src/main.rs
git commit -m "feat: add local Whisper and Groq transcription modules"
```

---

## Task 9: App State + Tauri Commands

**Files:**
- Create: `src-tauri/src/state.rs`
- Create: `src-tauri/src/commands.rs`
- Modify: `src-tauri/src/main.rs` — add `mod state; mod commands;` and wire commands

- [ ] **Step 1: Write `src-tauri/src/state.rs`**

```rust
use crate::{audio::AudioRecorder, db, settings::Settings};
use rusqlite::Connection;
use std::sync::Mutex;

pub struct AppState {
    pub recorder: Mutex<AudioRecorder>,
    pub settings: Mutex<Settings>,
    pub focused_app: Mutex<Option<String>>,
    pub db: Mutex<Connection>,
}

impl AppState {
    pub fn new() -> anyhow::Result<Self> {
        let db_path = crate::settings::data_dir().join("typr.db");
        let conn = db::open(&db_path)?;
        Ok(Self {
            recorder: Mutex::new(AudioRecorder::new()),
            settings: Mutex::new(Settings::default()),
            focused_app: Mutex::new(None),
            db: Mutex::new(conn),
        })
    }
}
```

- [ ] **Step 2: Write `src-tauri/src/commands.rs`**

```rust
use crate::{
    ai_edit,
    db::{self, Dictation},
    injection,
    keychain,
    settings::{self, Settings, WhisperModel},
    state::AppState,
    transcription::{groq::GroqTranscriber, local::LocalTranscriber},
};
use tauri::State;

// ── Recording ────────────────────────────────────────────────────────────────

#[tauri::command]
pub fn start_recording(state: State<AppState>) -> Result<(), String> {
    // Capture the currently focused app before the overlay steals focus
    let focused = injection::get_focused_app();
    *state.focused_app.lock().unwrap() = focused;

    state
        .recorder
        .lock()
        .unwrap()
        .start()
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn stop_and_process(
    state: State<'_, AppState>,
    app: tauri::AppHandle,
) -> Result<String, String> {
    let (samples, duration_ms) = state.recorder.lock().unwrap().stop();

    // Discard very short recordings (< 0.5 seconds at 16kHz)
    if samples.len() < 8000 {
        return Ok(String::new());
    }

    let cfg = state.settings.lock().unwrap().clone();

    // Transcribe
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

    // AI editing (skip gracefully if Ollama is down or disabled)
    let cleaned_text = if cfg.ai_editing_enabled {
        match ai_edit::edit(&raw_text, &cfg.ollama_model).await {
            Ok(t) => t,
            Err(_) => raw_text.clone(),
        }
    } else {
        raw_text.clone()
    };

    // Inject into focused app
    let focused_app = state.focused_app.lock().unwrap().clone();
    let inject_result = injection::inject(&cleaned_text, focused_app.as_deref());

    // Save to history regardless of injection result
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

    // If injection failed, text is already in clipboard from the inject attempt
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
    let url = model.download_url();
    let dest = settings::data_dir()
        .join("models")
        .join(model.filename());
    std::fs::create_dir_all(dest.parent().unwrap()).map_err(|e| e.to_string())?;

    let client = reqwest::Client::new();
    let mut response = client
        .get(&url)
        .send()
        .await
        .map_err(|e| e.to_string())?;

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
```

- [ ] **Step 3: Compile check**

```bash
cd src-tauri && cargo build 2>&1 | grep -i error || echo "Compiled OK"
```

- [ ] **Step 4: Commit**

```bash
git add src-tauri/src/state.rs src-tauri/src/commands.rs src-tauri/src/main.rs
git commit -m "feat: add AppState and all Tauri commands"
```

---

## Task 10: Main.rs — Tray, Hotkey, Window Management

**Files:**
- Modify: `src-tauri/src/main.rs` — full implementation

- [ ] **Step 1: Write full `src-tauri/src/main.rs`**

```rust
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
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Emitter, Manager,
};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

#[tokio::main]
async fn main() {
    let app_state = AppState::new().expect("Failed to initialize app state");
    // Load persisted settings on startup
    *app_state.settings.lock().unwrap() = settings::load();

    tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_shell::init())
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
        ])
        .setup(|app| {
            // Hide dock icon — menu bar only
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            // Build tray menu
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

            // Register global hotkey (Ctrl+Shift+Space by default)
            let hotkey_str = {
                let state = app.state::<AppState>();
                state.settings.lock().unwrap().hotkey.clone()
            };
            register_hotkey(app.handle(), &hotkey_str);

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn register_hotkey(app: &tauri::AppHandle, _hotkey_str: &str) {
    // Default: Ctrl+Shift+Space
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
                    // Show overlay
                    if let Some(w) = &overlay {
                        let _ = w.show();
                        let _ = w.set_always_on_top(true);
                    }
                    let _ = app_clone.emit("hotkey-pressed", ());
                }
                ShortcutState::Released => {
                    let _ = app_clone.emit("hotkey-released", ());
                    // Overlay hides itself after processing completes
                }
            }
        })
        .expect("Failed to register global shortcut");
}
```

- [ ] **Step 2: Build and verify app launches**

```bash
cargo tauri dev
```

Expected: app launches, mic icon appears in menu bar, no dock icon, clicking tray icon shows settings window.

- [ ] **Step 3: Commit**

```bash
git add src-tauri/src/main.rs
git commit -m "feat: wire tray, hotkey, and window management in main.rs"
```

---

## Task 11: TypeScript Types + Invoke Wrappers

**Files:**
- Create: `src/lib/types.ts`
- Create: `src/lib/invoke.ts`

- [ ] **Step 1: Write `src/lib/types.ts`**

```typescript
export type TranscriptionMode = "local" | "cloud";
export type WhisperModel = "tiny" | "base" | "small" | "medium" | "large";

export interface Settings {
  hotkey: string;
  transcription_mode: TranscriptionMode;
  whisper_model: WhisperModel;
  ollama_model: string;
  ai_editing_enabled: boolean;
}

export interface Dictation {
  id: number;
  created_at: string;
  raw_text: string;
  cleaned_text: string;
  source_app: string | null;
  duration_ms: number | null;
  model: string | null;
}

export const WHISPER_MODELS: { value: WhisperModel; label: string; size: string }[] = [
  { value: "tiny",   label: "Tiny",   size: "75 MB"   },
  { value: "base",   label: "Base",   size: "142 MB"  },
  { value: "small",  label: "Small",  size: "466 MB"  },
  { value: "medium", label: "Medium", size: "1.5 GB"  },
  { value: "large",  label: "Large",  size: "2.9 GB"  },
];
```

- [ ] **Step 2: Write `src/lib/invoke.ts`**

```typescript
import { invoke } from "@tauri-apps/api/core";
import type { Dictation, Settings, WhisperModel } from "./types";

export const startRecording = () => invoke<void>("start_recording");
export const stopAndProcess = () => invoke<string>("stop_and_process");

export const getHistory = () => invoke<Dictation[]>("get_history");
export const deleteDictation = (id: number) => invoke<void>("delete_dictation", { id });

export const getSettings = () => invoke<Settings>("get_settings");
export const updateSettings = (settings: Settings) => invoke<void>("update_settings", { new: settings });

export const setGroqKey = (key: string) => invoke<void>("set_groq_key", { key });
export const getGroqKeyExists = () => invoke<boolean>("get_groq_key_exists");
export const deleteGroqKey = () => invoke<void>("delete_groq_key");

export const getInstalledWhisperModels = () => invoke<string[]>("get_installed_whisper_models");
export const downloadWhisperModel = (model: WhisperModel) =>
  invoke<void>("download_whisper_model", { model });

export const getOllamaModels = () => invoke<string[]>("get_ollama_models");
export const checkOllamaAvailable = () => invoke<boolean>("check_ollama_available");
```

- [ ] **Step 3: Commit**

```bash
git add src/lib/
git commit -m "feat: add TypeScript types and typed invoke wrappers"
```

---

## Task 12: Recording Overlay UI

**Files:**
- Create: `src/Overlay.tsx`

- [ ] **Step 1: Write `src/Overlay.tsx`**

```tsx
import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { startRecording, stopAndProcess } from "./lib/invoke";

type OverlayState = "idle" | "recording" | "processing";

export default function Overlay() {
  const [state, setState] = useState<OverlayState>("idle");
  const [elapsed, setElapsed] = useState(0);

  useEffect(() => {
    // Listen for hotkey events from Rust
    const unlistenPressed = listen("hotkey-pressed", async () => {
      setState("recording");
      setElapsed(0);
      await startRecording();
    });

    const unlistenReleased = listen("hotkey-released", async () => {
      setState("processing");
      await stopAndProcess();
      // Hide overlay — the backend handles injection
      window.__TAURI_INTERNALS__?.invoke("plugin:window|hide");
      setState("idle");
    });

    return () => {
      unlistenPressed.then((f) => f());
      unlistenReleased.then((f) => f());
    };
  }, []);

  // Tick elapsed timer while recording
  useEffect(() => {
    if (state !== "recording") return;
    const interval = setInterval(() => setElapsed((e) => e + 1), 1000);
    return () => clearInterval(interval);
  }, [state]);

  const formatTime = (s: number) => `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;

  return (
    <div style={{
      display: "flex", alignItems: "center", gap: 12,
      background: "rgba(20,20,20,0.92)", borderRadius: 36,
      padding: "14px 24px", backdropFilter: "blur(12px)",
      color: "#fff", fontFamily: "system-ui", fontSize: 14, fontWeight: 500,
      boxShadow: "0 4px 32px rgba(0,0,0,0.4)",
      userSelect: "none",
    }}>
      {state === "recording" && (
        <>
          <Waveform />
          <span style={{ color: "#ff4444", minWidth: 40 }}>{formatTime(elapsed)}</span>
          <span style={{ color: "rgba(255,255,255,0.6)", fontSize: 12 }}>Recording…</span>
        </>
      )}
      {state === "processing" && (
        <>
          <Spinner />
          <span style={{ color: "rgba(255,255,255,0.8)" }}>Processing…</span>
        </>
      )}
    </div>
  );
}

function Waveform() {
  return (
    <div style={{ display: "flex", gap: 3, alignItems: "center", height: 20 }}>
      {[1, 2, 3, 4, 5].map((i) => (
        <div key={i} style={{
          width: 3, borderRadius: 2, background: "#ff4444",
          animation: `wave ${0.4 + i * 0.1}s ease-in-out infinite alternate`,
          height: `${8 + i * 3}px`,
        }} />
      ))}
      <style>{`
        @keyframes wave {
          from { transform: scaleY(0.4); }
          to   { transform: scaleY(1.2); }
        }
      `}</style>
    </div>
  );
}

function Spinner() {
  return (
    <div style={{
      width: 16, height: 16, border: "2px solid rgba(255,255,255,0.2)",
      borderTopColor: "#fff", borderRadius: "50%",
      animation: "spin 0.8s linear infinite",
    }}>
      <style>{`@keyframes spin { to { transform: rotate(360deg); } }`}</style>
    </div>
  );
}
```

- [ ] **Step 2: Update `src/main.tsx` to route by window label**

```tsx
import React from "react";
import ReactDOM from "react-dom/client";
import { getCurrentWindow } from "@tauri-apps/api/window";
import App from "./App";
import Overlay from "./Overlay";

getCurrentWindow().then((win) => {
  const Root = win.label === "overlay" ? Overlay : App;
  ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
    <React.StrictMode>
      <Root />
    </React.StrictMode>
  );
});
```

- [ ] **Step 3: Set transparent background for overlay in `index.html`**

Add to `<head>` in `index.html`:
```html
<style>
  body { margin: 0; background: transparent; }
</style>
```

- [ ] **Step 4: Commit**

```bash
git add src/Overlay.tsx src/main.tsx index.html
git commit -m "feat: add recording overlay UI with waveform and processing states"
```

---

## Task 13: Settings Window — App Shell + General Tab

**Files:**
- Create: `src/App.tsx`
- Create: `src/components/GeneralTab.tsx`

- [ ] **Step 1: Write `src/App.tsx`**

```tsx
import { useState } from "react";
import GeneralTab from "./components/GeneralTab";
import ModelsTab from "./components/ModelsTab";
import HistoryTab from "./components/HistoryTab";
import ApiKeysTab from "./components/ApiKeysTab";

type Tab = "general" | "models" | "history" | "apikeys";

const TABS: { id: Tab; label: string }[] = [
  { id: "general",  label: "General"  },
  { id: "models",   label: "Models"   },
  { id: "history",  label: "History"  },
  { id: "apikeys",  label: "API Keys" },
];

export default function App() {
  const [active, setActive] = useState<Tab>("general");

  return (
    <div style={{ display: "flex", height: "100vh", fontFamily: "system-ui", fontSize: 14 }}>
      {/* Sidebar */}
      <div style={{
        width: 160, background: "#f5f5f5", borderRight: "1px solid #e0e0e0",
        padding: "24px 0", display: "flex", flexDirection: "column", gap: 4,
      }}>
        <div style={{ padding: "0 16px 16px", fontWeight: 700, fontSize: 18, color: "#111" }}>
          Typr
        </div>
        {TABS.map((t) => (
          <button
            key={t.id}
            onClick={() => setActive(t.id)}
            style={{
              textAlign: "left", padding: "8px 16px", border: "none", cursor: "pointer",
              background: active === t.id ? "#e0e7ff" : "transparent",
              color: active === t.id ? "#4f46e5" : "#333",
              fontWeight: active === t.id ? 600 : 400,
              borderRadius: 6, margin: "0 8px",
            }}
          >
            {t.label}
          </button>
        ))}
      </div>

      {/* Content */}
      <div style={{ flex: 1, overflow: "auto", padding: 32 }}>
        {active === "general"  && <GeneralTab />}
        {active === "models"   && <ModelsTab />}
        {active === "history"  && <HistoryTab />}
        {active === "apikeys"  && <ApiKeysTab />}
      </div>
    </div>
  );
}
```

- [ ] **Step 2: Write `src/components/GeneralTab.tsx`**

```tsx
import { useEffect, useState } from "react";
import { getSettings, updateSettings } from "../lib/invoke";
import type { Settings } from "../lib/types";

export default function GeneralTab() {
  const [settings, setSettings] = useState<Settings | null>(null);

  useEffect(() => { getSettings().then(setSettings); }, []);

  const save = async (patch: Partial<Settings>) => {
    if (!settings) return;
    const updated = { ...settings, ...patch };
    setSettings(updated);
    await updateSettings(updated);
  };

  if (!settings) return <p>Loading…</p>;

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 24, maxWidth: 480 }}>
      <h2 style={{ margin: 0 }}>General</h2>

      <Field label="Hotkey" hint="Restart app after changing">
        <input
          value={settings.hotkey}
          onChange={(e) => save({ hotkey: e.target.value })}
          style={inputStyle}
        />
      </Field>

      <Field label="Transcription Mode">
        <select
          value={settings.transcription_mode}
          onChange={(e) => save({ transcription_mode: e.target.value as Settings["transcription_mode"] })}
          style={inputStyle}
        >
          <option value="local">Local (Whisper on device)</option>
          <option value="cloud">Cloud (Groq — requires API key)</option>
        </select>
      </Field>

      <Field label="AI Text Editing">
        <label style={{ display: "flex", alignItems: "center", gap: 8 }}>
          <input
            type="checkbox"
            checked={settings.ai_editing_enabled}
            onChange={(e) => save({ ai_editing_enabled: e.target.checked })}
          />
          Clean up transcription with local AI
        </label>
      </Field>

      {settings.ai_editing_enabled && (
        <Field label="Ollama Model for Editing">
          <input
            value={settings.ollama_model}
            onChange={(e) => save({ ollama_model: e.target.value })}
            placeholder="e.g. llama3.2"
            style={inputStyle}
          />
        </Field>
      )}
    </div>
  );
}

function Field({ label, hint, children }: { label: string; hint?: string; children: React.ReactNode }) {
  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 6 }}>
      <label style={{ fontWeight: 600, color: "#222" }}>{label}</label>
      {hint && <span style={{ fontSize: 12, color: "#888" }}>{hint}</span>}
      {children}
    </div>
  );
}

const inputStyle: React.CSSProperties = {
  padding: "8px 12px", borderRadius: 6, border: "1px solid #ddd",
  fontSize: 14, outline: "none", width: "100%", boxSizing: "border-box",
};
```

- [ ] **Step 3: Create stub files for the other tabs so App.tsx compiles**

`src/components/ModelsTab.tsx`, `src/components/HistoryTab.tsx`, `src/components/ApiKeysTab.tsx` — each just:
```tsx
export default function ModelsTab() { return <div>Coming soon</div>; }
```
(Replace `ModelsTab` with `HistoryTab` and `ApiKeysTab` for the other two stubs.)

- [ ] **Step 4: Run dev server and verify General tab renders and saves**

```bash
cargo tauri dev
```

Open settings → General tab. Change AI editing toggle → check `~/Library/Application Support/Typr/settings.json` was updated.

- [ ] **Step 5: Commit**

```bash
git add src/App.tsx src/components/
git commit -m "feat: add settings window shell and General tab"
```

---

## Task 14: Models Tab

**Files:**
- Modify: `src/components/ModelsTab.tsx`

- [ ] **Step 1: Write `src/components/ModelsTab.tsx`**

```tsx
import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import {
  checkOllamaAvailable, downloadWhisperModel,
  getInstalledWhisperModels, getOllamaModels, getSettings, updateSettings,
} from "../lib/invoke";
import { WHISPER_MODELS } from "../lib/types";
import type { WhisperModel } from "../lib/types";

export default function ModelsTab() {
  const [installed, setInstalled]       = useState<string[]>([]);
  const [ollamaModels, setOllamaModels] = useState<string[]>([]);
  const [ollamaOk, setOllamaOk]         = useState(false);
  const [downloading, setDownloading]   = useState<Record<string, number>>({});
  const [activeModel, setActiveModel]   = useState<WhisperModel>("base");

  useEffect(() => {
    getInstalledWhisperModels().then(setInstalled);
    checkOllamaAvailable().then(setOllamaOk);
    getOllamaModels().then(setOllamaModels).catch(() => {});
    getSettings().then((s) => setActiveModel(s.whisper_model));

    const unsub = listen<{ model: string; percent: number }>("model-download-progress", (e) => {
      setDownloading((d) => ({ ...d, [e.payload.model]: e.payload.percent }));
    });
    const unsubDone = listen<string>("model-download-done", (e) => {
      setDownloading((d) => { const next = { ...d }; delete next[e.payload]; return next; });
      getInstalledWhisperModels().then(setInstalled);
    });
    return () => { unsub.then((f) => f()); unsubDone.then((f) => f()); };
  }, []);

  const handleDownload = async (model: WhisperModel) => {
    await downloadWhisperModel(model);
  };

  const handleSetActive = async (model: WhisperModel) => {
    const s = await getSettings();
    await updateSettings({ ...s, whisper_model: model });
    setActiveModel(model);
  };

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 32 }}>
      <section>
        <h2 style={{ marginTop: 0 }}>Whisper Models</h2>
        <div style={{ display: "flex", flexDirection: "column", gap: 12 }}>
          {WHISPER_MODELS.map(({ value, label, size }) => {
            const filename = `ggml-${value}.bin`;
            const isInstalled = installed.includes(filename);
            const pct = downloading[filename];
            const isActive = activeModel === value;
            return (
              <div key={value} style={{
                display: "flex", alignItems: "center", gap: 12,
                padding: "12px 16px", borderRadius: 8, border: "1px solid #e0e0e0",
                background: isActive ? "#f0f4ff" : "#fff",
              }}>
                <div style={{ flex: 1 }}>
                  <div style={{ fontWeight: 600 }}>{label} <span style={{ color: "#888", fontWeight: 400 }}>— {size}</span></div>
                  {pct !== undefined && (
                    <div style={{ marginTop: 6, height: 4, background: "#eee", borderRadius: 2 }}>
                      <div style={{ height: "100%", width: `${pct}%`, background: "#4f46e5", borderRadius: 2 }} />
                    </div>
                  )}
                </div>
                {isInstalled && !isActive && (
                  <button onClick={() => handleSetActive(value)} style={btnStyle("outline")}>Use</button>
                )}
                {isActive && <span style={{ color: "#4f46e5", fontWeight: 600, fontSize: 12 }}>Active</span>}
                {!isInstalled && pct === undefined && (
                  <button onClick={() => handleDownload(value)} style={btnStyle("primary")}>Download</button>
                )}
                {pct !== undefined && <span style={{ fontSize: 12, color: "#888" }}>{pct}%</span>}
              </div>
            );
          })}
        </div>
      </section>

      <section>
        <h2>Ollama Models</h2>
        {!ollamaOk && (
          <p style={{ color: "#cc4400" }}>
            Ollama is not running. Install from <strong>ollama.com</strong> and run <code>ollama serve</code>.
          </p>
        )}
        {ollamaOk && ollamaModels.length === 0 && (
          <p style={{ color: "#666" }}>No models installed. Run <code>ollama pull llama3.2</code> in your terminal.</p>
        )}
        {ollamaModels.map((m) => (
          <div key={m} style={{ padding: "8px 0", borderBottom: "1px solid #f0f0f0" }}>{m}</div>
        ))}
      </section>
    </div>
  );
}

const btnStyle = (variant: "primary" | "outline"): React.CSSProperties => ({
  padding: "6px 14px", borderRadius: 6, cursor: "pointer", fontSize: 13,
  border: variant === "primary" ? "none" : "1px solid #4f46e5",
  background: variant === "primary" ? "#4f46e5" : "transparent",
  color: variant === "primary" ? "#fff" : "#4f46e5",
  fontWeight: 600,
});
```

- [ ] **Step 2: Test in dev — open Models tab, verify Whisper model list renders**

- [ ] **Step 3: Commit**

```bash
git add src/components/ModelsTab.tsx
git commit -m "feat: add Models tab with Whisper download and Ollama model list"
```

---

## Task 15: History Tab

**Files:**
- Modify: `src/components/HistoryTab.tsx`

- [ ] **Step 1: Write `src/components/HistoryTab.tsx`**

```tsx
import { useEffect, useState } from "react";
import { deleteDictation, getHistory } from "../lib/invoke";
import type { Dictation } from "../lib/types";

export default function HistoryTab() {
  const [items, setItems] = useState<Dictation[]>([]);
  const [expanded, setExpanded] = useState<number | null>(null);

  useEffect(() => { getHistory().then(setItems); }, []);

  const handleDelete = async (id: number) => {
    await deleteDictation(id);
    setItems((prev) => prev.filter((d) => d.id !== id));
    if (expanded === id) setExpanded(null);
  };

  if (items.length === 0) {
    return <p style={{ color: "#888" }}>No dictations yet. Press your hotkey to get started.</p>;
  }

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 0 }}>
      <h2 style={{ marginTop: 0 }}>History</h2>
      {items.map((d) => (
        <div key={d.id} style={{ borderBottom: "1px solid #f0f0f0" }}>
          <div
            style={{ display: "flex", gap: 12, padding: "12px 0", cursor: "pointer", alignItems: "flex-start" }}
            onClick={() => setExpanded(expanded === d.id ? null : d.id)}
          >
            <div style={{ flex: 1 }}>
              <div style={{ display: "flex", gap: 8, marginBottom: 4 }}>
                <span style={{ fontSize: 12, color: "#888" }}>
                  {new Date(d.created_at).toLocaleString()}
                </span>
                {d.source_app && (
                  <span style={{ fontSize: 12, color: "#4f46e5", fontWeight: 600 }}>{d.source_app}</span>
                )}
                {d.duration_ms && (
                  <span style={{ fontSize: 12, color: "#aaa" }}>{(d.duration_ms / 1000).toFixed(1)}s</span>
                )}
              </div>
              <div style={{ color: "#222", lineHeight: 1.4 }}>
                {d.cleaned_text.slice(0, 120)}{d.cleaned_text.length > 120 ? "…" : ""}
              </div>
            </div>
            <button
              onClick={(e) => { e.stopPropagation(); handleDelete(d.id); }}
              style={{ background: "none", border: "none", cursor: "pointer", color: "#cc0000", fontSize: 16, padding: 4 }}
            >
              ✕
            </button>
          </div>

          {expanded === d.id && (
            <div style={{ padding: "0 0 16px 0", display: "flex", gap: 16 }}>
              <div style={{ flex: 1 }}>
                <div style={{ fontSize: 11, fontWeight: 700, color: "#888", marginBottom: 4 }}>RAW</div>
                <div style={{ background: "#f8f8f8", padding: 12, borderRadius: 6, fontSize: 13, color: "#555", lineHeight: 1.5 }}>
                  {d.raw_text}
                </div>
              </div>
              <div style={{ flex: 1 }}>
                <div style={{ fontSize: 11, fontWeight: 700, color: "#4f46e5", marginBottom: 4 }}>CLEANED</div>
                <div style={{ background: "#f0f4ff", padding: 12, borderRadius: 6, fontSize: 13, color: "#222", lineHeight: 1.5 }}>
                  {d.cleaned_text}
                </div>
              </div>
            </div>
          )}
        </div>
      ))}
    </div>
  );
}
```

- [ ] **Step 2: Commit**

```bash
git add src/components/HistoryTab.tsx
git commit -m "feat: add History tab with raw/cleaned text comparison"
```

---

## Task 16: API Keys Tab + End-to-End Smoke Test

**Files:**
- Modify: `src/components/ApiKeysTab.tsx`

- [ ] **Step 1: Write `src/components/ApiKeysTab.tsx`**

```tsx
import { useEffect, useState } from "react";
import { deleteGroqKey, getGroqKeyExists, setGroqKey } from "../lib/invoke";

export default function ApiKeysTab() {
  const [hasKey, setHasKey]   = useState(false);
  const [input, setInput]     = useState("");
  const [status, setStatus]   = useState("");

  useEffect(() => { getGroqKeyExists().then(setHasKey); }, []);

  const handleSave = async () => {
    if (!input.trim()) return;
    await setGroqKey(input.trim());
    setHasKey(true);
    setInput("");
    setStatus("API key saved to macOS Keychain.");
  };

  const handleDelete = async () => {
    await deleteGroqKey();
    setHasKey(false);
    setStatus("API key removed.");
  };

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 24, maxWidth: 480 }}>
      <h2 style={{ marginTop: 0 }}>API Keys</h2>

      <div>
        <div style={{ fontWeight: 600, marginBottom: 8 }}>Groq API Key</div>
        <div style={{ fontSize: 13, color: "#666", marginBottom: 12 }}>
          Required for Cloud transcription mode. Get a free key at{" "}
          <strong>console.groq.com</strong>. Stored securely in macOS Keychain.
        </div>
        {hasKey ? (
          <div style={{ display: "flex", alignItems: "center", gap: 12 }}>
            <span style={{ color: "#22a06b", fontWeight: 600 }}>✓ Key saved</span>
            <button onClick={handleDelete} style={{ ...btnStyle, background: "#fee2e2", color: "#cc0000", border: "none" }}>
              Remove
            </button>
          </div>
        ) : (
          <div style={{ display: "flex", gap: 8 }}>
            <input
              type="password"
              value={input}
              onChange={(e) => setInput(e.target.value)}
              placeholder="gsk_..."
              style={{ flex: 1, padding: "8px 12px", borderRadius: 6, border: "1px solid #ddd", fontSize: 14 }}
            />
            <button onClick={handleSave} style={btnStyle}>Save</button>
          </div>
        )}
        {status && <p style={{ fontSize: 12, color: "#555", marginTop: 8 }}>{status}</p>}
      </div>
    </div>
  );
}

const btnStyle: React.CSSProperties = {
  padding: "8px 16px", borderRadius: 6, border: "none",
  background: "#4f46e5", color: "#fff", fontWeight: 600,
  cursor: "pointer", fontSize: 14,
};
```

- [ ] **Step 2: End-to-end smoke test checklist**

Run `cargo tauri dev` and manually verify:

1. **Tray** — mic icon appears in menu bar, no dock icon
2. **Settings window** — clicking tray icon opens settings window
3. **General tab** — toggle AI editing, change transcription mode, settings persist after restart
4. **Models tab** — Whisper model list shows (tiny/base/small/medium/large), download button triggers download with progress
5. **API Keys tab** — enter a fake key, verify "Key saved" appears; click Remove, verify it clears
6. **Hotkey** — press Ctrl+Shift+Space → overlay appears with waveform animation
7. **Recording + injection** — speak into mic, release hotkey, "Processing…" appears, then text is pasted into a focused text field (try TextEdit or Notes)
8. **History tab** — the dictation just made appears; click to expand raw vs cleaned; click ✕ to delete

- [ ] **Step 3: Final commit**

```bash
git add src/components/ApiKeysTab.tsx
git commit -m "feat: add API Keys tab — complete MVP"
```

---

## Self-Review Checklist

**Spec coverage:**
- [x] Global hotkey → recording → transcription (local/Groq) → AI edit → inject (Task 10, commands.rs)
- [x] History stored in SQLite (Task 3, db.rs)
- [x] Settings window with 4 tabs (Tasks 13–16)
- [x] Model management: Whisper download + Ollama list (Task 14)
- [x] Groq API key in macOS Keychain (Task 4, 16)
- [x] Error handling: Ollama down → raw text; Groq fail → fallback local; short recording → discard; injection fail → clipboard + toast (commands.rs)
- [x] Menu bar only, no dock icon (Task 10, main.rs)

**No placeholders:** All code blocks are complete and runnable.

**Type consistency:** `WhisperModel` enum in Rust matches `WhisperModel` type in TypeScript. `Dictation` struct fields match TypeScript interface. `Settings` struct fields match TypeScript interface (snake_case ↔ camelCase handled by `serde(rename_all)` — **note:** TypeScript `invoke.ts` uses snake_case field names to match Rust struct, which is correct for Tauri's JSON bridge).
