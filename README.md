# Typr 🎙️

**Typr** is a minimal, blazing-fast, cross-platform dictation app built with Tauri. It stays in your system tray and lets you transcribe your voice directly into any application with a simple global hotkey.

![Typr Logo](logo.png)

## ✨ Features

- ⌨️ **Global Hotkey**: Press `Ctrl+Shift+Space` (default) to start/stop recording from anywhere.
- 🚀 **Direct Injection**: Transcribed text is automatically pasted into your currently focused application.
- 🧠 **Hybrid Intelligence**:
  - **Local Mode**: Use `whisper.cpp` sidecars for 100% private, offline transcription.
  - **Cloud Mode**: Use **Groq** for near-instant, high-accuracy cloud transcription.
- 🧼 **Smart Cleanup**: Automatically formats text, fixes capitalization, and handles punctuation.
- 🔐 **Secure by Design**: API keys are stored in your system's secure keychain (macOS Keychain / Windows Credential Manager).
- 📜 **History**: Keep track of your previous dictations.

## 🛠️ Tech Stack

- **Frontend**: React + Vite + TypeScript
- **Backend**: Rust + Tauri v2
- **Audio**: `cpal` for high-performance audio capture
- **Transcription**: `whisper.cpp` (local) and Groq API (cloud)
- **UI**: Apple-inspired minimal design system

## 🚀 Getting Started

### Prerequisites

- [Node.js](https://nodejs.org/) (v18+)
- [Rust](https://www.rust-lang.org/)
- [Tauri Dependencies](https://tauri.app/v1/guides/getting-started/prerequisites)

### Installation

1. Clone the repository:
   ```bash
   git clone https://github.com/maximaciediting-cell/typer-voicetotext.git
   cd typer-voicetotext
   ```

2. Install dependencies:
   ```bash
   npm install
   ```

3. Run in development mode:
   ```bash
   npm run tauri dev
   ```

## 🏗️ Building for Production

To create a production bundle for your OS:

```bash
npm run tauri build
```

The installer will be located in `src-tauri/target/release/bundle/`.

## 🔒 Security

Typr prioritizes your privacy:
- Local transcription stays on your machine.
- Cloud transcription uses Groq's high-speed API.
- Your API keys are **never** stored in plain text files; they are managed by the operating system's secure keychain.

## 📄 License

MIT © [Maximiliano Maciel](https://github.com/maximaciediting-cell)
