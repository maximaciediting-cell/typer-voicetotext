import { useState } from "react";
import GeneralTab from "./components/GeneralTab";
import ModelsTab from "./components/ModelsTab";
import HistoryTab from "./components/HistoryTab";
import ApiKeysTab from "./components/ApiKeysTab";

type Tab = "general" | "models" | "history" | "apikeys";

const TABS: { id: Tab; label: string }[] = [
  { id: "general",  label: "General"  },
  { id: "models",   label: "Models"   },
  { id: "history",  label: "History"  },
  { id: "apikeys",  label: "API Keys" },
];

export default function App() {
  const [active, setActive] = useState<Tab>("general");

  return (
    <div style={{
      display: "flex", height: "100vh",
      fontFamily: "-apple-system, 'SF Pro Text', 'Helvetica Neue', sans-serif",
      fontSize: 13, background: "#f2f2f7", color: "#1d1d1f",
      WebkitFontSmoothing: "antialiased" as never,
    }}>
      {/* Sidebar */}
      <div style={{
        width: 176, flexShrink: 0,
        background: "rgba(250,250,252,0.98)",
        borderRight: "1px solid rgba(0,0,0,0.09)",
        display: "flex", flexDirection: "column",
        padding: "20px 0 16px",
      }}>
        {/* App identity */}
        <div style={{
          display: "flex", alignItems: "center", gap: 10,
          padding: "0 18px 20px",
        }}>
          <div style={{
            width: 30, height: 30, borderRadius: 8, flexShrink: 0,
            background: "linear-gradient(145deg, #1a8cff 0%, #0055d4 100%)",
            display: "flex", alignItems: "center", justifyContent: "center",
          }}>
            <svg width="16" height="16" viewBox="0 0 24 24" fill="#fff">
              <path d="M12 1a4 4 0 0 0-4 4v6a4 4 0 0 0 8 0V5a4 4 0 0 0-4-4z"/>
              <path d="M19 10a1 1 0 0 0-2 0 5 5 0 0 1-10 0 1 1 0 0 0-2 0 7 7 0 0 0 6 6.92V20H9a1 1 0 0 0 0 2h6a1 1 0 0 0 0-2h-2v-3.08A7 7 0 0 0 19 10z"/>
            </svg>
          </div>
          <span style={{ fontSize: 15, fontWeight: 600, color: "#1d1d1f", letterSpacing: "-0.01em" }}>
            Typr
          </span>
        </div>

        {/* Nav */}
        <div style={{ padding: "0 8px", display: "flex", flexDirection: "column", gap: 1 }}>
          {TABS.map((t) => (
            <button
              key={t.id}
              onClick={() => setActive(t.id)}
              style={{
                display: "flex", alignItems: "center",
                padding: "7px 10px", border: "none", cursor: "pointer",
                borderRadius: 7, width: "100%", textAlign: "left",
                fontFamily: "inherit", fontSize: 13,
                background: active === t.id ? "#0071e3" : "transparent",
                color: active === t.id ? "#ffffff" : "#3c3c43",
                fontWeight: active === t.id ? 500 : 400,
                transition: "background 0.1s ease",
              }}
            >
              {t.label}
            </button>
          ))}
        </div>
      </div>

      {/* Content */}
      <div style={{ flex: 1, overflow: "auto", padding: "28px 32px" }}>
        {active === "general"  && <GeneralTab />}
        {active === "models"   && <ModelsTab />}
        {active === "history"  && <HistoryTab />}
        {active === "apikeys"  && <ApiKeysTab />}
      </div>
    </div>
  );
}
