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
