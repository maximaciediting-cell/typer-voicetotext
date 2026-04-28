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
    <div style={{ display: "flex", height: "100vh", fontFamily: "system-ui", fontSize: 14 }}>
      <div style={{
        width: 160, background: "#f5f5f5", borderRight: "1px solid #e0e0e0",
        padding: "24px 0", display: "flex", flexDirection: "column", gap: 4,
      }}>
        <div style={{ padding: "0 16px 16px", fontWeight: 700, fontSize: 18, color: "#111" }}>
          Typr
        </div>
        {TABS.map((t) => (
          <button
            key={t.id}
            onClick={() => setActive(t.id)}
            style={{
              textAlign: "left", padding: "8px 16px", border: "none", cursor: "pointer",
              background: active === t.id ? "#e0e7ff" : "transparent",
              color: active === t.id ? "#4f46e5" : "#333",
              fontWeight: active === t.id ? 600 : 400,
              borderRadius: 6, margin: "0 8px",
            }}
          >
            {t.label}
          </button>
        ))}
      </div>
      <div style={{ flex: 1, overflow: "auto", padding: 32 }}>
        {active === "general"  && <GeneralTab />}
        {active === "models"   && <ModelsTab />}
        {active === "history"  && <HistoryTab />}
        {active === "apikeys"  && <ApiKeysTab />}
      </div>
    </div>
  );
}
