import { useEffect, useRef, useState } from "react";
import {
  getSettings, updateSettings, updateHotkey, updateToggleHotkey,
  getAutostart, setAutostart, getMicrophones,
  checkAccessibility, openAccessibilitySettings,
} from "../lib/invoke";
import type { Settings } from "../lib/types";
import { PageTitle, Section, Row, Toggle, SmallButton, selectStyle } from "./ui";

function formatHotkey(s: string) {
  return s.split("+").map((p) => {
    switch (p) {
      case "ctrl":  return "⌃";
      case "shift": return "⇧";
      case "alt":   return "⌥";
      case "meta":  return "⌘";
      default: return p.charAt(0).toUpperCase() + p.slice(1);
    }
  }).join(" ");
}

export default function GeneralTab() {
  const [settings, setSettings]                   = useState<Settings | null>(null);
  const [recording, setRecording]                 = useState(false);
  const [pendingHotkey, setPendingHotkey]         = useState<string | null>(null);
  const [recordingToggle, setRecordingToggle]     = useState(false);
  const [pendingToggle, setPendingToggle]         = useState<string | null>(null);
  const [autostart, setAutostartState]            = useState(false);
  const [microphones, setMicrophones]             = useState<string[]>([]);
  const [accessibilityGranted, setAccessibilityGranted] = useState<boolean | null>(null);
  const recorderRef      = useRef<HTMLDivElement>(null);
  const toggleRecorderRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    getSettings().then(setSettings);
    getAutostart().then(setAutostartState);
    getMicrophones().then(setMicrophones);
    checkAccessibility().then(setAccessibilityGranted);
  }, []);

  const save = async (patch: Partial<Settings>) => {
    if (!settings) return;
    const updated = { ...settings, ...patch };
    setSettings(updated);
    await updateSettings(updated);
  };

  const parseKey = (e: React.KeyboardEvent): string | null => {
    const mods: string[] = [];
    if (e.ctrlKey)  mods.push("ctrl");
    if (e.shiftKey) mods.push("shift");
    if (e.altKey)   mods.push("alt");
    if (e.metaKey)  mods.push("meta");
    const c = e.code;
    let key = "";
    if (c.startsWith("Key"))        key = c.slice(3).toLowerCase();
    else if (c.startsWith("Digit")) key = c.slice(5);
    else if (c === "Space")         key = "space";
    else if (c === "Enter")         key = "enter";
    else if (c === "Escape")        key = "escape";
    else if (c === "Backspace")     key = "backspace";
    else if (c === "Tab")           key = "tab";
    else if (c === "Delete")        key = "delete";
    else if (/^F\d+$/.test(c))     key = c.toLowerCase();
    else return null;
    if (!mods.length) return null;
    return [...mods, key].join("+");
  };

  const handleKeyDown = (e: React.KeyboardEvent) => {
    e.preventDefault();
    const combo = parseKey(e);
    if (!combo) return;
    setPendingHotkey(combo);
    setRecording(false);
  };

  const handleToggleKeyDown = (e: React.KeyboardEvent) => {
    e.preventDefault();
    const combo = parseKey(e);
    if (!combo) return;
    setPendingToggle(combo);
    setRecordingToggle(false);
  };

  const saveHotkey = async () => {
    if (!pendingHotkey || !settings) return;
    await updateHotkey(pendingHotkey);
    setSettings({ ...settings, hotkey: pendingHotkey });
    setPendingHotkey(null);
  };

  const saveToggleHotkey = async () => {
    if (!pendingToggle || !settings) return;
    await updateToggleHotkey(pendingToggle);
    setSettings({ ...settings, toggle_hotkey: pendingToggle });
    setPendingToggle(null);
  };

  const clearToggleHotkey = async () => {
    if (!settings) return;
    await updateToggleHotkey(null);
    setSettings({ ...settings, toggle_hotkey: null });
  };

  const startRecording = () => {
    setRecording(true);
    setPendingHotkey(null);
    setTimeout(() => recorderRef.current?.focus(), 0);
  };

  const startRecordingToggle = () => {
    setRecordingToggle(true);
    setPendingToggle(null);
    setTimeout(() => toggleRecorderRef.current?.focus(), 0);
  };

  if (!settings) return <div style={{ color: "#8e8e93", fontSize: 13 }}>Loading…</div>;

  return (
    <div style={{ maxWidth: 500 }}>
      <PageTitle>General</PageTitle>

      {accessibilityGranted === false && (
        <div style={{
          display: "flex", alignItems: "center", justifyContent: "space-between",
          gap: 12, padding: "10px 14px", borderRadius: 8, marginBottom: 20,
          background: "rgba(255,149,0,0.1)", border: "1px solid rgba(255,149,0,0.3)",
        }}>
          <div>
            <div style={{ fontSize: 13, fontWeight: 600, color: "#1d1d1f", marginBottom: 2 }}>
              Accessibility access required
            </div>
            <div style={{ fontSize: 12, color: "#636366" }}>
              Auto-paste won't work without it. Grant access, then restart Typr.
            </div>
          </div>
          <SmallButton onClick={() => openAccessibilitySettings()}>
            Open Settings
          </SmallButton>
        </div>
      )}

      <Section title="Input">
        <Row label="Hotkey" hint="Press your shortcut while the box is focused">
          <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
            <div
              ref={recorderRef}
              tabIndex={0}
              onKeyDown={recording ? handleKeyDown : undefined}
              onBlur={() => setRecording(false)}
              onClick={startRecording}
              style={{
                padding: "4px 10px", borderRadius: 6,
                border: recording ? "1.5px solid #0071e3" : "1.5px solid rgba(0,0,0,0.12)",
                background: recording ? "rgba(0,113,227,0.05)" : "#f2f2f7",
                fontFamily: "-apple-system, monospace",
                fontSize: 12, fontWeight: 500,
                color: recording ? "#0071e3" : "#1d1d1f",
                cursor: "pointer", outline: "none",
                minWidth: 88, textAlign: "center", whiteSpace: "nowrap",
                transition: "border-color 0.15s, background 0.15s",
              }}
            >
              {recording ? "Press shortcut…" : formatHotkey(pendingHotkey ?? settings.hotkey)}
            </div>
            {pendingHotkey && <SmallButton onClick={saveHotkey}>Save</SmallButton>}
          </div>
        </Row>

        <Row label="Toggle Hotkey" hint="Press once to start recording · press again to stop">
          <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
            <div
              ref={toggleRecorderRef}
              tabIndex={0}
              onKeyDown={recordingToggle ? handleToggleKeyDown : undefined}
              onBlur={() => setRecordingToggle(false)}
              onClick={startRecordingToggle}
              style={{
                padding: "4px 10px", borderRadius: 6,
                border: recordingToggle ? "1.5px solid #0071e3" : "1.5px solid rgba(0,0,0,0.12)",
                background: recordingToggle ? "rgba(0,113,227,0.05)" : "#f2f2f7",
                fontFamily: "-apple-system, monospace",
                fontSize: 12, fontWeight: 500,
                color: recordingToggle ? "#0071e3" : (settings.toggle_hotkey ? "#1d1d1f" : "#8e8e93"),
                cursor: "pointer", outline: "none",
                minWidth: 88, textAlign: "center", whiteSpace: "nowrap",
                transition: "border-color 0.15s, background 0.15s",
              }}
            >
              {recordingToggle ? "Press shortcut…" : (pendingToggle ? formatHotkey(pendingToggle) : (settings.toggle_hotkey ? formatHotkey(settings.toggle_hotkey) : "Not set"))}
            </div>
            {pendingToggle && <SmallButton onClick={saveToggleHotkey}>Save</SmallButton>}
            {!pendingToggle && settings.toggle_hotkey && <SmallButton onClick={clearToggleHotkey}>Clear</SmallButton>}
          </div>
        </Row>

        <Row label="Microphone" last>
          <select
            value={settings.microphone_id ?? ""}
            onChange={(e) => save({ microphone_id: e.target.value || null })}
            style={selectStyle}
          >
            <option value="">System Default</option>
            {microphones.map((m) => (
              <option key={m} value={m}>{m}</option>
            ))}
          </select>
        </Row>
      </Section>

      <Section title="Transcription">
        <Row label="Mode">
          <select
            value={settings.transcription_mode}
            onChange={(e) => save({ transcription_mode: e.target.value as Settings["transcription_mode"] })}
            style={selectStyle}
          >
            <option value="local">Local (Whisper)</option>
            <option value="cloud">Cloud (Groq)</option>
          </select>
        </Row>
        <Row
          label="AI Text Cleanup"
          hint="Smart formatting — detects lists, fixes grammar, removes filler words"
          last={!settings.ai_editing_enabled}
        >
          <Toggle
            checked={settings.ai_editing_enabled}
            onChange={(v) => save({ ai_editing_enabled: v })}
          />
        </Row>
        {settings.ai_editing_enabled && (
          <Row
            label="AI Provider"
            last={settings.ai_provider !== "ollama"}
          >
            <select
              value={settings.ai_provider}
              onChange={(e) => save({ ai_provider: e.target.value as Settings["ai_provider"] })}
              style={selectStyle}
            >
              <option value="groq">Groq (Cloud)</option>
              <option value="ollama">Ollama (Local — Free)</option>
            </select>
          </Row>
        )}
        {settings.ai_editing_enabled && settings.ai_provider === "ollama" && (
          <Row label="Ollama Model" hint='Must be running at localhost:11434' last>
            <input
              type="text"
              value={settings.ollama_model}
              onChange={(e) => save({ ollama_model: e.target.value })}
              placeholder="llama3.2:3b"
              style={{
                ...selectStyle,
                width: 140,
                padding: "4px 8px",
              }}
            />
          </Row>
        )}
      </Section>

      <Section title="System">
        <Row label="Launch at Login" last>
          <Toggle
            checked={autostart}
            onChange={async (v) => {
              await setAutostart(v);
              setAutostartState(v);
            }}
          />
        </Row>
      </Section>
    </div>
  );
}
