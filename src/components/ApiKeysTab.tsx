import { useEffect, useState } from "react";
import { deleteGroqKey, getGroqKeyExists, setGroqKey } from "../lib/invoke";
import { PageTitle, Section, Row, SmallButton } from "./ui";

export default function ApiKeysTab() {
  const [hasKey, setHasKey] = useState(false);
  const [input, setInput]   = useState("");
  const [saved, setSaved]   = useState(false);

  useEffect(() => { getGroqKeyExists().then(setHasKey); }, []);

  const handleSave = async () => {
    if (!input.trim()) return;
    await setGroqKey(input.trim());
    setHasKey(true);
    setInput("");
    setSaved(true);
    setTimeout(() => setSaved(false), 2500);
  };

  const handleDelete = async () => {
    await deleteGroqKey();
    setHasKey(false);
  };

  return (
    <div style={{ maxWidth: 500 }}>
      <PageTitle>API Keys</PageTitle>

      <Section title="Groq">
        <Row
          label="API Key"
          hint="Required for Cloud transcription. Get a free key at console.groq.com"
          last
        >
          {hasKey ? (
            <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
              <span style={{ fontSize: 12, color: "#34c759", fontWeight: 500 }}>
                {saved ? "Saved ✓" : "✓ Active"}
              </span>
              <SmallButton onClick={handleDelete} variant="destructive">Remove</SmallButton>
            </div>
          ) : (
            <div style={{ display: "flex", gap: 8, alignItems: "center" }}>
              <input
                type="password"
                value={input}
                onChange={(e) => setInput(e.target.value)}
                onKeyDown={(e) => e.key === "Enter" && handleSave()}
                placeholder="gsk_..."
                style={{
                  padding: "4px 10px", borderRadius: 6,
                  border: "1px solid rgba(0,0,0,0.14)",
                  background: "#f2f2f7", fontSize: 12,
                  fontFamily: "inherit", color: "#1d1d1f",
                  outline: "none", width: 164,
                }}
              />
              <SmallButton onClick={handleSave}>Save</SmallButton>
            </div>
          )}
        </Row>
      </Section>
    </div>
  );
}
