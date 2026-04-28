import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";

type OverlayState = "idle" | "recording" | "processing";

export default function Overlay() {
  const [state, setState] = useState<OverlayState>("idle");
  const [elapsed, setElapsed] = useState(0);

  useEffect(() => {
    const unlistenPressed = listen("hotkey-pressed", async () => {
      setState("recording");
      setElapsed(0);
      await invoke("start_recording");
    });

    const unlistenReleased = listen("hotkey-released", async () => {
      setState("processing");
      await invoke("stop_and_process");
      const win = await getCurrentWindow();
      await win.hide();
      setState("idle");
    });

    return () => {
      unlistenPressed.then((f) => f());
      unlistenReleased.then((f) => f());
    };
  }, []);

  useEffect(() => {
    if (state !== "recording") return;
    const interval = setInterval(() => setElapsed((e) => e + 1), 1000);
    return () => clearInterval(interval);
  }, [state]);

  const formatTime = (s: number) =>
    `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;

  return (
    <div style={{
      display: "flex", alignItems: "center", gap: 12,
      background: "rgba(20,20,20,0.92)", borderRadius: 36,
      padding: "14px 24px", backdropFilter: "blur(12px)",
      color: "#fff", fontFamily: "system-ui", fontSize: 14, fontWeight: 500,
      boxShadow: "0 4px 32px rgba(0,0,0,0.4)",
      userSelect: "none", height: "100vh", boxSizing: "border-box",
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
