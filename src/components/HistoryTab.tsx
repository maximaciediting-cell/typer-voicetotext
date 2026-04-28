import { useEffect, useState } from "react";
import { deleteDictation, getHistory } from "../lib/invoke";
import type { Dictation } from "../lib/types";

export default function HistoryTab() {
  const [items, setItems] = useState<Dictation[]>([]);
  const [expanded, setExpanded] = useState<number | null>(null);

  useEffect(() => { getHistory().then(setItems); }, []);

  const handleDelete = async (id: number) => {
    await deleteDictation(id);
    setItems((prev) => prev.filter((d) => d.id !== id));
    if (expanded === id) setExpanded(null);
  };

  if (items.length === 0) {
    return (
      <div>
        <h2 style={{ marginTop: 0 }}>History</h2>
        <p style={{ color: "#888" }}>No dictations yet. Press your hotkey to get started.</p>
      </div>
    );
  }

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 0 }}>
      <h2 style={{ marginTop: 0 }}>History</h2>
      {items.map((d) => (
        <div key={d.id} style={{ borderBottom: "1px solid #f0f0f0" }}>
          <div
            style={{ display: "flex", gap: 12, padding: "12px 0", cursor: "pointer", alignItems: "flex-start" }}
            onClick={() => setExpanded(expanded === d.id ? null : d.id)}
          >
            <div style={{ flex: 1 }}>
              <div style={{ display: "flex", gap: 8, marginBottom: 4 }}>
                <span style={{ fontSize: 12, color: "#888" }}>
                  {new Date(d.created_at).toLocaleString()}
                </span>
                {d.source_app && (
                  <span style={{ fontSize: 12, color: "#4f46e5", fontWeight: 600 }}>{d.source_app}</span>
                )}
                {d.duration_ms && (
                  <span style={{ fontSize: 12, color: "#aaa" }}>{(d.duration_ms / 1000).toFixed(1)}s</span>
                )}
              </div>
              <div style={{ color: "#222", lineHeight: 1.4 }}>
                {d.cleaned_text.slice(0, 120)}{d.cleaned_text.length > 120 ? "…" : ""}
              </div>
            </div>
            <button
              onClick={(e) => { e.stopPropagation(); handleDelete(d.id); }}
              style={{ background: "none", border: "none", cursor: "pointer", color: "#cc0000", fontSize: 16, padding: 4 }}
            >
              ✕
            </button>
          </div>

          {expanded === d.id && (
            <div style={{ padding: "0 0 16px 0", display: "flex", gap: 16 }}>
              <div style={{ flex: 1 }}>
                <div style={{ fontSize: 11, fontWeight: 700, color: "#888", marginBottom: 4 }}>RAW</div>
                <div style={{ background: "#f8f8f8", padding: 12, borderRadius: 6, fontSize: 13, color: "#555", lineHeight: 1.5 }}>
                  {d.raw_text}
                </div>
              </div>
              <div style={{ flex: 1 }}>
                <div style={{ fontSize: 11, fontWeight: 700, color: "#4f46e5", marginBottom: 4 }}>CLEANED</div>
                <div style={{ background: "#f0f4ff", padding: 12, borderRadius: 6, fontSize: 13, color: "#222", lineHeight: 1.5 }}>
                  {d.cleaned_text}
                </div>
              </div>
            </div>
          )}
        </div>
      ))}
    </div>
  );
}
