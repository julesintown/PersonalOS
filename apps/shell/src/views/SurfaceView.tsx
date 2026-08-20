import { useState } from "react";
import { api } from "../api";
import { Pill, useAsync } from "../ui";
import type { Nav } from "../App";

// A web object rendered as a *surface* inside the OS (briefing §19/§20): the
// site fills the frame, with only Ambit's own thin controls — no address bar,
// no tabs. The iframe is one replaceable WebEngineAdapter backend; a native
// engine (WebKit/Servo) can swap in later without changing this contract.
export function SurfaceView({ id, nav }: { id: string; nav: Nav }) {
  const obj = useAsync(() => api.object(id), [id]);
  const activities = useAsync(() => api.activities(), []);
  const [msg, setMsg] = useState<string | null>(null);
  const [showHint, setShowHint] = useState(true);

  if (obj.error) return <div className="error">{obj.error}</div>;
  if (!obj.data) return <div className="muted">lädt…</div>;
  const o = obj.data;
  const uri = o.origin.uri;

  if (!uri) {
    return (
      <div className="detail">
        <button className="back" onClick={() => nav({ view: "home" })}>← start</button>
        <div className="muted">Dieses Objekt hat keine Web-Adresse — als Datei ansehen:</div>
        <button onClick={() => nav({ view: "object", id })}>details / inhalt ▸</button>
      </div>
    );
  }

  let host = uri;
  try { host = new URL(uri).host; } catch { /* keep raw */ }

  return (
    <div className="surface">
      <div className="surface-bar">
        <button className="back" onClick={() => nav({ view: "home" })}>←</button>
        <span className="surface-title clip">{host}</span>
        <Pill kind={o.persistence === "pinned" ? "pin" : "cache"}>{o.persistence}</Pill>
        <span className="spacer" />
        {o.persistence !== "pinned" && (
          <button className="small primary" onClick={() => api.keep(o.id).then(() => obj.reload())}>
            behalten
          </button>
        )}
        <select
          className="small"
          defaultValue=""
          onChange={(e) => {
            const aid = e.target.value;
            if (aid) api.attach(aid, o.id).then(() => setMsg("→ zu kontext hinzugefügt"));
          }}
        >
          <option value="">＋ kontext…</option>
          {activities.data?.map((c) => (
            <option key={c.activity.id} value={c.activity.id}>{c.activity.title}</option>
          ))}
        </select>
        <button className="small ghost" onClick={() => nav({ view: "object", id })}>details</button>
      </div>

      {showHint && (
        <div className="surface-hint">
          Lädt die Seite nicht? Manche Seiten (z. B. Google) verbieten das Einbetten.
          <button className="small ghost" onClick={() => nav({ view: "object", id })}>gecachten inhalt zeigen</button>
          <button className="small ghost" onClick={() => setShowHint(false)}>ok, ausblenden</button>
        </div>
      )}
      {msg && <div className="surface-hint">{msg}</div>}

      <iframe
        className="surface-frame"
        src={uri}
        title={host}
        referrerPolicy="no-referrer"
      />
    </div>
  );
}
