import type { CSSProperties, ReactNode } from "react";

export function PageTitle({ children }: { children: ReactNode }) {
  return (
    <h1 style={{
      fontSize: 22, fontWeight: 700, color: "#1d1d1f",
      margin: "0 0 22px", letterSpacing: "-0.02em",
    }}>
      {children}
    </h1>
  );
}

export function Section({ title, children }: { title: string; children: ReactNode }) {
  return (
    <div style={{ marginBottom: 24 }}>
      <div style={{
        fontSize: 11, fontWeight: 600, color: "#6e6e73",
        textTransform: "uppercase", letterSpacing: "0.06em",
        marginBottom: 6, paddingLeft: 4,
      }}>
        {title}
      </div>
      <div style={{
        background: "#ffffff", borderRadius: 10,
        border: "1px solid rgba(0,0,0,0.07)", overflow: "hidden",
      }}>
        {children}
      </div>
    </div>
  );
}

export function Row({
  label, hint, children, last,
}: {
  label: string; hint?: string; children: ReactNode; last?: boolean;
}) {
  return (
    <div style={{
      display: "flex", alignItems: "center", padding: "0 16px",
      minHeight: 44, gap: 16,
      borderBottom: last ? "none" : "1px solid rgba(0,0,0,0.06)",
    }}>
      <div style={{ flex: 1, paddingRight: 8 }}>
        <div style={{ fontSize: 13, color: "#1d1d1f" }}>{label}</div>
        {hint && <div style={{ fontSize: 11, color: "#8e8e93", marginTop: 1 }}>{hint}</div>}
      </div>
      <div style={{ display: "flex", alignItems: "center", flexShrink: 0 }}>
        {children}
      </div>
    </div>
  );
}

export function Toggle({
  checked, onChange,
}: {
  checked: boolean; onChange: (v: boolean) => void;
}) {
  return (
    <div
      role="switch"
      aria-checked={checked}
      onClick={() => onChange(!checked)}
      style={{
        width: 34, height: 20, borderRadius: 10,
        background: checked ? "#34c759" : "#d1d1d6",
        cursor: "pointer", padding: 2, boxSizing: "border-box",
        display: "flex", alignItems: "center",
        justifyContent: checked ? "flex-end" : "flex-start",
        transition: "background 0.18s ease", flexShrink: 0,
      }}
    >
      <div style={{
        width: 16, height: 16, borderRadius: "50%", background: "#fff",
        boxShadow: "0 1.5px 3px rgba(0,0,0,0.22), 0 0 0 0.5px rgba(0,0,0,0.06)",
        flexShrink: 0,
      }} />
    </div>
  );
}

export function SmallButton({
  onClick, children, variant = "primary",
}: {
  onClick: () => void; children: ReactNode; variant?: "primary" | "destructive" | "ghost";
}) {
  const styles: Record<string, CSSProperties> = {
    primary:     { background: "#0071e3", color: "#fff" },
    destructive: { background: "rgba(255,59,48,0.1)", color: "#ff3b30" },
    ghost:       { background: "rgba(0,0,0,0.06)", color: "#1d1d1f" },
  };
  return (
    <button
      onClick={onClick}
      style={{
        padding: "4px 12px", borderRadius: 6, border: "none",
        fontFamily: "inherit", fontSize: 12, fontWeight: 500,
        cursor: "pointer", whiteSpace: "nowrap",
        ...styles[variant],
      }}
    >
      {children}
    </button>
  );
}

export const selectStyle: CSSProperties = {
  padding: "4px 8px", borderRadius: 6,
  border: "1px solid rgba(0,0,0,0.14)",
  background: "#f2f2f7", fontSize: 12,
  fontFamily: "inherit", color: "#1d1d1f",
  outline: "none", cursor: "pointer",
};
