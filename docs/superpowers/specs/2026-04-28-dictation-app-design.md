# Typr — Dictation App Design Spec
Date: 2026-04-28

## Overview
A macOS menu bar dictation app built with Tauri 2.x. Press a global hotkey, speak, and the cleaned text is auto-typed into whatever app was focused. Inspired by Wispr Flow. Personal use, runs entirely locally and for free.

---

## Tech Stack

| Layer | Technology |
|---|---|
| Framework | Tauri 2.x (Rust backend + React/TypeScript frontend) |
| Local transcription | `whisper-rs` (Rust bindings to whisper.cpp, ggml models) |
| Cloud transcription | Groq API (optional, free tier) |
| AI text editing | Ollama REST API (`localhost:11434`) |
| Audio capture | `cpal` crate |
| Text injection | `enigo` crate (clipboard write + simulate Cmd+V) |
| History storage | SQLite via `rusqlite` |
| Settings storage | Tauri store plugin (`settings.json`) |
| API key storage | macOS Keychain via Tauri `keyring` plugin |

---

## Core Flow

```
1. Hotkey pressed
   → capture which app/window currently has focus
   → start audio recording via cpal
   → show floating recording overlay

2. Hotkey released (or pressed again)
   → stop recording

3. Transcription (user-selected mode):
   → Local: whisper-rs processes audio → raw text
   → Cloud: audio bytes sent to Groq API → raw text

4. AI editing (if enabled + Ollama running):
   → POST raw text to Ollama with cleanup prompt → cleaned text

5. Text injection:
   → write cleaned text to pasteboard
   → restore focus to previously focused app
   → simulate Cmd+V via enigo

6. Persist:
   → save dictation record to SQLite

7. Overlay dismisses
```

---

## UI

### Menu Bar
- Mic icon in macOS status bar
- Click → opens main settings window
- No dock icon (LSUIElement = true)

### Recording Overlay
A small floating pill centered on screen:
- **Recording state**: animated waveform + elapsed timer (0:00)
- **Processing state**: spinner + "Processing…" label
- Dismisses automatically after text is injected

### Main Settings Window — 4 Tabs

#### 1. General
- Hotkey configuration (click to rebind)
- Transcription mode toggle: Local / Cloud (Groq)
- AI editing toggle (on/off)
- Ollama model selector (for editing)
- Groq API key input field (shown only when Cloud mode is active)

#### 2. Models
- **Whisper models**: list of sizes (tiny / base / small / medium / large) with file size, download button, progress bar, active indicator
- **Ollama models**: fetched from `GET localhost:11434/api/tags`, shows installed models, "Pull model" text input to download new ones with streaming progress

#### 3. History
- Scrollable list: timestamp | source app | cleaned text preview
- Click row → expand to show raw transcript vs. cleaned text side-by-side
- Delete button per entry

#### 4. API Keys
- Groq API key field, stored in macOS Keychain

---

## Data Storage

### SQLite — `~/Library/Application Support/Typr/typr.db`

```sql
CREATE TABLE dictations (
  id           INTEGER PRIMARY KEY AUTOINCREMENT,
  created_at   DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  raw_text     TEXT NOT NULL,
  cleaned_text TEXT NOT NULL,
  source_app   TEXT,
  duration_ms  INTEGER,
  model        TEXT
);
```

### File Paths
- Whisper models: `~/Library/Application Support/Typr/models/`
- Settings: `~/Library/Application Support/Typr/settings.json`
- Groq API key: macOS Keychain (never on disk in plaintext)

### Settings Schema (settings.json)
```json
{
  "hotkey": "CmdRight+CmdRight",
  "transcription_mode": "local",
  "whisper_model": "base",
  "ollama_model": "llama3",
  "ai_editing_enabled": true
}
```

---

## Error Handling

| Scenario | Behavior |
|---|---|
| No mic permission | Alert on first launch; graceful error if denied |
| Ollama not running | Skip AI editing, inject raw Whisper text, show toast warning |
| Groq API fails / no internet | Auto-fallback to local Whisper, notify user |
| No Whisper model downloaded | Overlay shows "No model installed — go to Models tab" |
| Recording too short (<0.5s) | Silently discard, no injection |
| Text injection fails (no focused text field) | Save to history + copy to clipboard, toast "Paste manually" |
| Ollama model not pulled | AI editing disabled in UI until model is selected |

---

## Cost
- Local mode (whisper-rs + Ollama): **$0, fully offline**
- Cloud mode (Groq): **free tier** (~28k audio seconds/day), optional

---

## Out of Scope (MVP)
- Snippets (voice shortcuts for templates)
- Custom personal dictionary
- Windows support
- Multi-language UI
