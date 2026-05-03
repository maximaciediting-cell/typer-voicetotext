import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";

type OverlayState = "idle" | "recording" | "processing";

function playTone(freq: number, freq2: number, duration: number) {
  const ctx = new AudioContext();
  const osc = ctx.createOscillator();
  const gain = ctx.createGain();
  osc.connect(gain);
  gain.connect(ctx.destination);
  osc.type = "sine";
  osc.frequency.setValueAtTime(freq, ctx.currentTime);
  osc.frequency.linearRampToValueAtTime(freq2, ctx.currentTime + duration);
  gain.gain.setValueAtTime(0.18, ctx.currentTime);
  gain.gain.exponentialRampToValueAtTime(0.001, ctx.currentTime + duration);
  osc.start(ctx.currentTime);
  osc.stop(ctx.currentTime + duration);
}

export default function Overlay() {
  const [state, setState] = useState<OverlayState>("idle");

  useEffect(() => {
    const unlistenPressed = listen("hotkey-pressed", async () => {
      playTone(440, 660, 0.12);
      setState("recording");
      await invoke("start_recording");
    });

    const unlistenReleased = listen("hotkey-released", async () => {
      playTone(660, 330, 0.15);
      setState("processing");
      const win = await getCurrentWindow();
      try {
        await invoke("stop_and_process");
      } finally {
        setState("idle");
        await win.hide();
      }
    });

    return () => {
      unlistenPressed.then((f) => f());
      unlistenReleased.then((f) => f());
    };
  }, []);

  const borderColor =
    state === "recording" ? "rgba(255,70,70,0.4)" : "rgba(255,255,255,0.1)";

  return (
    <div style={{
      display: "flex", alignItems: "center", justifyContent: "center",
      background: "rgba(16,16,20,0.9)", borderRadius: 9999,
      backdropFilter: "blur(16px)", overflow: "hidden",
      border: `1px solid ${borderColor}`,
      transition: "border-color 0.15s ease",
      userSelect: "none", width: "100vw", height: "100vh", boxSizing: "border-box",
    }}>
      {state === "recording" && <Waveform />}
      {state === "processing" && <Dots />}
    </div>
  );
}

function Waveform() {
  const heights = [6, 10, 14, 12, 8, 13, 7];
  const delays =  [0, 0.08, 0.16, 0.12, 0.04, 0.2, 0.1];
  return (
    <div style={{ display: "flex", gap: 2, alignItems: "center", height: 18 }}>
      {heights.map((h, i) => (
        <div key={i} style={{
          width: 2.5, borderRadius: 2,
          background: "linear-gradient(to top, #ff3b3b, #ff8c42)",
          height: `${h}px`,
          animation: `wave ${0.4 + i * 0.06}s ease-in-out infinite alternate`,
          animationDelay: `${delays[i]}s`,
        }} />
      ))}
      <style>{`
        @keyframes wave {
          from { transform: scaleY(0.25); }
          to   { transform: scaleY(1); }
        }
      `}</style>
    </div>
  );
}

function Dots() {
  return (
    <div style={{ display: "flex", gap: 5, alignItems: "center" }}>
      {[0, 1, 2].map((i) => (
        <div key={i} style={{
          width: 5, height: 5, borderRadius: "50%",
          background: "rgba(255,255,255,0.85)",
          animation: "bounce 0.9s ease-in-out infinite",
          animationDelay: `${i * 0.2}s`,
        }} />
      ))}
      <style>{`
        @keyframes bounce {
          0%, 80%, 100% { transform: scale(0.5); opacity: 0.35; }
          40% { transform: scale(1); opacity: 1; }
        }
      `}</style>
    </div>
  );
}
