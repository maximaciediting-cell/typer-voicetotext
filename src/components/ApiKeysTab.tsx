import { useEffect, useState } from "react";
import { deleteGroqKey, getGroqKeyExists, setGroqKey } from "../lib/invoke";

export default function ApiKeysTab() {
  const [hasKey, setHasKey]   = useState(false);
  const [input, setInput]     = useState("");
  const [status, setStatus]   = useState("");

  useEffect(() => { getGroqKeyExists().then(setHasKey); }, []);

  const handleSave = async () => {
    if (!input.trim()) return;
    await setGroqKey(input.trim());
    setHasKey(true);
    setInput("");
    setStatus("API key saved to macOS Keychain.");
  };

  const handleDelete = async () => {
    await deleteGroqKey();
    setHasKey(false);
    setStatus("API key removed.");
  };

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 24, maxWidth: 480 }}>
      <h2 style={{ marginTop: 0 }}>API Keys</h2>

      <div>
        <div style={{ fontWeight: 600, marginBottom: 8 }}>Groq API Key</div>
        <div style={{ fontSize: 13, color: "#666", marginBottom: 12 }}>
          Required for Cloud transcription mode. Get a free key at{" "}
          <strong>console.groq.com</strong>. Stored securely in macOS Keychain.
        </div>
        {hasKey ? (
          <div style={{ display: "flex", alignItems: "center", gap: 12 }}>
            <span style={{ color: "#22a06b", fontWeight: 600 }}>✓ Key saved</span>
            <button
              onClick={handleDelete}
              style={{ ...btnStyle, background: "#fee2e2", color: "#cc0000", border: "none" }}
            >
              Remove
            </button>
          </div>
        ) : (
          <div style={{ display: "flex", gap: 8 }}>
            <input
              type="password"
              value={input}
              onChange={(e) => setInput(e.target.value)}
              onKeyDown={(e) => e.key === "Enter" && handleSave()}
              placeholder="gsk_..."
              style={{ flex: 1, padding: "8px 12px", borderRadius: 6, border: "1px solid #ddd", fontSize: 14 }}
            />
            <button onClick={handleSave} style={btnStyle}>Save</button>
          </div>
        )}
        {status && <p style={{ fontSize: 12, color: "#555", marginTop: 8 }}>{status}</p>}
      </div>
    </div>
  );
}

const btnStyle: React.CSSProperties = {
  padding: "8px 16px", borderRadius: 6, border: "none",
  background: "#4f46e5", color: "#fff", fontWeight: 600,
  cursor: "pointer", fontSize: 14,
};
