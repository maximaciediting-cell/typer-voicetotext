export type TranscriptionMode = "local" | "cloud";
export type AiProvider = "groq" | "ollama" | "builtin";
export type WhisperModel = "tiny" | "base" | "small" | "medium" | "large";

export interface Settings {
  hotkey: string;
  transcription_mode: TranscriptionMode;
  whisper_model: WhisperModel;
  ai_editing_enabled: boolean;
  microphone_id: string | null;
  ai_provider: AiProvider;
  ollama_model: string;
  toggle_hotkey: string | null;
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
