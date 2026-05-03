import { useEffect, useState } from "react";
import { deleteDictation, getHistory } from "../lib/invoke";
import type { Dictation } from "../lib/types";
import { PageTitle } from "./ui";

export default function HistoryTab() {
  const [items, setItems]       = useState<Dictation[]>([]);
  const [expanded, setExpanded] = useState<number | null>(null);

  useEffect(() => { getHistory().then(setItems); }, []);

  const handleDelete = async (id: number) => {
    await deleteDictation(id);
    setItems((prev) => prev.filter((d) => d.id !== id));
    if (expanded === id) setExpanded(null);
  };

  if (items.length === 0) {
    return (
      <div style={{ maxWidth: 500 }}>
        <PageTitle>History</PageTitle>
        <div style={{
          background: "#fff", borderRadius: 10,
          border: "1px solid rgba(0,0,0,0.07)",
          padding: "36px 20px", textAlign: "center",
          color: "#8e8e93", fontSize: 13,
        }}>
          No dictations yet. Press your hotkey to get started.
        </div>
      </div>
    );
  }

  return (
    <div style={{ maxWidth: 500 }}>
      <PageTitle>History</PageTitle>
      <div style={{
        background: "#fff", borderRadius: 10,
        border: "1px solid rgba(0,0,0,0.07)", overflow: "hidden",
      }}>
        {items.map((d, idx) => {
          const isLast     = idx === items.length - 1;
          const isExpanded = expanded === d.id;

          return (
            <div
              key={d.id}
              style={{ borderBottom: isLast && !isExpanded ? "none" : "1px solid rgba(0,0,0,0.06)" }}
            >
              <div
                style={{
                  display: "flex", gap: 12, padding: "11px 16px",
                  cursor: "pointer", alignItems: "flex-start",
                }}
                onClick={() => setExpanded(isExpanded ? null : d.id)}
              >
                <div style={{ flex: 1, minWidth: 0 }}>
                  <div style={{ display: "flex", gap: 7, alignItems: "center", marginBottom: 3, flexWrap: "wrap" }}>
                    <span style={{ fontSize: 11, color: "#8e8e93" }}>
                      {new Date(d.created_at).toLocaleString()}
                    </span>
                    {d.source_app && (
                      <span style={{
                        fontSize: 10, fontWeight: 600, color: "#0071e3",
                        background: "rgba(0,113,227,0.08)",
                        padding: "1px 5px", borderRadius: 3,
                      }}>
                        {d.source_app}
                      </span>
                    )}
                    {d.duration_ms != null && (
                      <span style={{ fontSize: 11, color: "#8e8e93" }}>
                        {(d.duration_ms / 1000).toFixed(1)}s
                      </span>
                    )}
                  </div>
                  <div style={{
                    fontSize: 13, color: "#1d1d1f", lineHeight: 1.4,
                    overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap",
                  }}>
                    {d.cleaned_text.slice(0, 110)}{d.cleaned_text.length > 110 ? "…" : ""}
                  </div>
                </div>
                <button
                  onClick={(e) => { e.stopPropagation(); handleDelete(d.id); }}
                  style={{
                    background: "none", border: "none", cursor: "pointer",
                    color: "#b0b0b5", fontSize: 13, padding: "2px 4px",
                    flexShrink: 0, borderRadius: 4, lineHeight: 1,
                  }}
                >
                  ✕
                </button>
              </div>

              {isExpanded && (
                <div style={{
                  padding: "0 16px 14px",
                  display: "grid", gridTemplateColumns: "1fr 1fr", gap: 10,
                }}>
                  <div>
                    <div style={{
                      fontSize: 10, fontWeight: 600, color: "#8e8e93",
                      textTransform: "uppercase", letterSpacing: "0.06em", marginBottom: 4,
                    }}>Raw</div>
                    <div style={{
                      background: "#f2f2f7", padding: 10, borderRadius: 7,
                      fontSize: 12, color: "#3c3c43", lineHeight: 1.5,
                    }}>
                      {d.raw_text || <em style={{ color: "#b0b0b5" }}>—</em>}
                    </div>
                  </div>
                  <div>
                    <div style={{
                      fontSize: 10, fontWeight: 600, color: "#0071e3",
                      textTransform: "uppercase", letterSpacing: "0.06em", marginBottom: 4,
                    }}>Cleaned</div>
                    <div style={{
                      background: "rgba(0,113,227,0.05)", padding: 10, borderRadius: 7,
                      fontSize: 12, color: "#1d1d1f", lineHeight: 1.5,
                    }}>
                      {d.cleaned_text || <em style={{ color: "#b0b0b5" }}>—</em>}
                    </div>
                  </div>
                </div>
              )}
            </div>
          );
        })}
      </div>
    </div>
  );
}
