import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import {
  downloadWhisperModel, getInstalledWhisperModels,
  getSettings, updateSettings,
} from "../lib/invoke";
import { WHISPER_MODELS } from "../lib/types";
import type { WhisperModel } from "../lib/types";
import { PageTitle, Section, SmallButton } from "./ui";

export default function ModelsTab() {
  const [installed, setInstalled]     = useState<string[]>([]);
  const [downloading, setDownloading] = useState<Record<string, number>>({});
  const [activeModel, setActiveModel] = useState<WhisperModel>("base");

  useEffect(() => {
    getInstalledWhisperModels().then(setInstalled);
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

  const handleSetActive = async (model: WhisperModel) => {
    const s = await getSettings();
    await updateSettings({ ...s, whisper_model: model });
    setActiveModel(model);
  };

  return (
    <div style={{ maxWidth: 500 }}>
      <PageTitle>Models</PageTitle>

      <Section title="Whisper — Local Transcription">
        {WHISPER_MODELS.map(({ value, label, size }, idx) => {
          const filename = `ggml-${value}.bin`;
          const isInstalled = installed.includes(filename);
          const pct = downloading[filename];
          const isActive = activeModel === value;
          const isLast = idx === WHISPER_MODELS.length - 1;

          return (
            <div
              key={value}
              style={{
                display: "flex", alignItems: "center",
                padding: "0 16px", minHeight: 50, gap: 12,
                borderBottom: isLast ? "none" : "1px solid rgba(0,0,0,0.06)",
                background: isActive ? "rgba(0,113,227,0.03)" : "transparent",
              }}
            >
              <div style={{ flex: 1 }}>
                <div style={{ display: "flex", alignItems: "center", gap: 8, marginBottom: pct !== undefined ? 6 : 0 }}>
                  <span style={{ fontSize: 13, color: "#1d1d1f" }}>{label}</span>
                  <span style={{ fontSize: 11, color: "#8e8e93" }}>{size}</span>
                  {isActive && (
                    <span style={{
                      fontSize: 10, fontWeight: 600, color: "#0071e3",
                      background: "rgba(0,113,227,0.1)",
                      padding: "1px 6px", borderRadius: 4,
                      textTransform: "uppercase", letterSpacing: "0.04em",
                    }}>
                      Active
                    </span>
                  )}
                </div>
                {pct !== undefined && (
                  <div style={{ height: 3, background: "rgba(0,0,0,0.08)", borderRadius: 2 }}>
                    <div style={{
                      height: "100%", width: `${pct}%`,
                      background: "#0071e3", borderRadius: 2,
                      transition: "width 0.2s ease",
                    }} />
                  </div>
                )}
              </div>

              <div style={{ flexShrink: 0 }}>
                {pct !== undefined && (
                  <span style={{ fontSize: 11, color: "#8e8e93" }}>{pct}%</span>
                )}
                {isInstalled && !isActive && pct === undefined && (
                  <SmallButton variant="ghost" onClick={() => handleSetActive(value)}>Use</SmallButton>
                )}
                {!isInstalled && pct === undefined && (
                  <SmallButton onClick={() => downloadWhisperModel(value)}>Download</SmallButton>
                )}
              </div>
            </div>
          );
        })}
      </Section>
    </div>
  );
}
