import { useEffect, useRef, useState } from "react";
import { getSettings, updateSettings, updateHotkey } from "../lib/invoke";
import type { Settings } from "../lib/types";

function formatHotkey(s: string) {
  return s.split("+").map((p) => {
    switch (p) {
      case "ctrl":  return "⌃";
      case "shift": return "⇧";
      case "alt":   return "⌥";
      case "meta":  return "⌘";
      default: return p.charAt(0).toUpperCase() + p.slice(1);
    }
  }).join("");
}

export default function GeneralTab() {
  const [settings, setSettings]         = useState<Settings | null>(null);
  const [recording, setRecording]       = useState(false);
  const [pendingHotkey, setPendingHotkey] = useState<string | null>(null);
  const recorderRef = useRef<HTMLDivElement>(null);

  useEffect(() => { getSettings().then(setSettings); }, []);

  const save = async (patch: Partial<Settings>) => {
    if (!settings) return;
    const updated = { ...settings, ...patch };
    setSettings(updated);
    await updateSettings(updated);
  };

  const handleKeyDown = (e: React.KeyboardEvent) => {
    e.preventDefault();
    const mods: string[] = [];
    if (e.ctrlKey)  mods.push("ctrl");
    if (e.shiftKey) mods.push("shift");
    if (e.altKey)   mods.push("alt");
    if (e.metaKey)  mods.push("meta");

    let key = "";
    const c = e.code;
    if (c.startsWith("Key"))   key = c.slice(3).toLowerCase();
    else if (c.startsWith("Digit")) key = c.slice(5);
    else if (c === "Space")    key = "space";
    else if (c === "Enter")    key = "enter";
    else if (c === "Escape")   key = "escape";
    else if (c === "Backspace") key = "backspace";
    else if (c === "Tab")      key = "tab";
    else if (c === "Delete")   key = "delete";
    else if (/^F\d+$/.test(c)) key = c.toLowerCase();
    else return;

    if (!mods.length) return; // require at least one modifier
    setPendingHotkey([...mods, key].join("+"));
    setRecording(false);
  };

  const saveHotkey = async () => {
    if (!pendingHotkey || !settings) return;
    await updateHotkey(pendingHotkey);
    setSettings({ ...settings, hotkey: pendingHotkey });
    setPendingHotkey(null);
  };

  const startRecording = () => {
    setRecording(true);
    setPendingHotkey(null);
    setTimeout(() => recorderRef.current?.focus(), 0);
  };

  if (!settings) return <p>Loading…</p>;

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 24, maxWidth: 480 }}>
      <h2 style={{ margin: 0 }}>General</h2>

      <Field label="Hotkey" hint="Click the box, then press your shortcut">
        <div style={{ display: "flex", gap: 8, alignItems: "center" }}>
          <div
            ref={recorderRef}
            tabIndex={0}
            onKeyDown={recording ? handleKeyDown : undefined}
            onBlur={() => setRecording(false)}
            onClick={startRecording}
            style={{
              flex: 1, padding: "8px 12px", borderRadius: 6, cursor: "pointer",
              border: recording ? "2px solid #4f46e5" : "1px solid #ddd",
              background: recording ? "#f0f4ff" : "#fff",
              fontFamily: "monospace", fontSize: 15, outline: "none",
              color: recording ? "#888" : "#111",
            }}
          >
            {recording ? "Press your shortcut…" : formatHotkey(pendingHotkey ?? settings.hotkey)}
          </div>
          {pendingHotkey && (
            <button onClick={saveHotkey} style={saveBtnStyle}>Save</button>
          )}
        </div>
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

const saveBtnStyle: React.CSSProperties = {
  padding: "8px 16px", borderRadius: 6, border: "none",
  background: "#4f46e5", color: "#fff", fontWeight: 600,
  cursor: "pointer", fontSize: 14, whiteSpace: "nowrap",
};
