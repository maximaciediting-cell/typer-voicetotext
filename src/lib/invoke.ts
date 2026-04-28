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
export const pullOllamaModel = (model: string) => invoke<void>("pull_ollama_model", { model });
export const updateHotkey = (hotkey: string) => invoke<void>("update_hotkey", { hotkey });
