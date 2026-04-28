import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import {
  checkOllamaAvailable, downloadWhisperModel,
  getInstalledWhisperModels, getOllamaModels, getSettings, updateSettings, pullOllamaModel,
} from "../lib/invoke";
import { WHISPER_MODELS } from "../lib/types";
import type { WhisperModel } from "../lib/types";

export default function ModelsTab() {
  const [installed, setInstalled]       = useState<string[]>([]);
  const [ollamaModels, setOllamaModels] = useState<string[]>([]);
  const [ollamaOk, setOllamaOk]         = useState(false);
  const [downloading, setDownloading]   = useState<Record<string, number>>({});
  const [activeModel, setActiveModel]   = useState<WhisperModel>("base");
  const [pullInput, setPullInput]       = useState("llama3.2");
  const [pulling, setPulling]           = useState<Record<string, { percent: number; status: string }>>({});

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
    const unsubPull = listen<{ model: string; percent: number; status: string }>("ollama-pull-progress", (e) => {
      setPulling((p) => ({ ...p, [e.payload.model]: { percent: e.payload.percent, status: e.payload.status } }));
    });
    const unsubPullDone = listen<string>("ollama-pull-done", (e) => {
      setPulling((p) => { const next = { ...p }; delete next[e.payload]; return next; });
      getOllamaModels().then(setOllamaModels).catch(() => {});
    });
    return () => {
      unsub.then((f) => f()); unsubDone.then((f) => f());
      unsubPull.then((f) => f()); unsubPullDone.then((f) => f());
    };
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
                  <div style={{ fontWeight: 600 }}>
                    {label} <span style={{ color: "#888", fontWeight: 400 }}>— {size}</span>
                  </div>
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
        {ollamaOk && (
          <>
            <div style={{ display: "flex", gap: 8, marginBottom: 16 }}>
              <input
                value={pullInput}
                onChange={(e) => setPullInput(e.target.value)}
                onKeyDown={(e) => e.key === "Enter" && pullInput.trim() && pullOllamaModel(pullInput.trim())}
                placeholder="Model name (e.g. llama3.2)"
                style={{ flex: 1, padding: "8px 12px", borderRadius: 6, border: "1px solid #ddd", fontSize: 14 }}
              />
              <button
                onClick={() => pullInput.trim() && pullOllamaModel(pullInput.trim())}
                disabled={!!pulling[pullInput.trim()]}
                style={btnStyle("primary")}
              >
                Pull
              </button>
            </div>

            {Object.entries(pulling).map(([model, info]) => (
              <div key={model} style={{ marginBottom: 12, padding: "10px 14px", background: "#f0f4ff", borderRadius: 8 }}>
                <div style={{ display: "flex", justifyContent: "space-between", marginBottom: 4 }}>
                  <span style={{ fontWeight: 600 }}>{model}</span>
                  <span style={{ fontSize: 12, color: "#888" }}>{info.status}</span>
                </div>
                <div style={{ height: 4, background: "#ddd", borderRadius: 2 }}>
                  <div style={{ height: "100%", width: `${info.percent}%`, background: "#4f46e5", borderRadius: 2, transition: "width 0.3s" }} />
                </div>
              </div>
            ))}

            {ollamaModels.length === 0 && Object.keys(pulling).length === 0 && (
              <p style={{ color: "#666", margin: 0 }}>No models installed yet. Pull one above.</p>
            )}
            {ollamaModels.map((m) => (
              <div key={m} style={{ padding: "8px 0", borderBottom: "1px solid #f0f0f0" }}>{m}</div>
            ))}
          </>
        )}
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
