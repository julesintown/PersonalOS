import { useState } from "react";
import { api } from "../api";
import { Pill, Section, useAsync, shortId } from "../ui";
import type { Nav } from "../App";

export function ObjectView({ id, nav }: { id: string; nav: Nav }) {
  const obj = useAsync(() => api.object(id), [id]);
  const activities = useAsync(() => api.activities(), []);
  const [msg, setMsg] = useState<string | null>(null);

  if (obj.error) return <div className="error">{obj.error}</div>;
  if (!obj.data) return <div className="muted">lädt…</div>;
  const o = obj.data;
  const isText = o.content.media_type.startsWith("text/") || o.content.media_type === "application/json";
  const isImage = o.content.media_type.startsWith("image/");

  return (
    <div className="detail">
      <button className="back" onClick={() => nav({ view: "home" })}>← Start</button>
      <div className="row-between">
        <h1 className="clip">{originLabel(o.origin)}</h1>
        <Pill kind={o.persistence === "pinned" ? "pin" : "cache"}>{o.persistence}</Pill>
      </div>

      <div className="kv">
        <div><span>Typ</span>{o.object_type} · {o.content.media_type}</div>
        <div><span>Kontrolle</span>{o.control === "user_controlled" ? "nutzerkontrolliert" : "extern"}</div>
        <div><span>Herkunft</span>{o.origin.kind}{o.origin.uri ? ` · ${o.origin.uri}` : ""}</div>
        <div><span>ID</span><code>{shortId(o.id)}</code></div>
      </div>

      <div className="actions">
        {o.origin.kind === "web" && (
          <button className="primary" onClick={() => nav({ view: "surface", id: o.id })}>
            als surface ansehen ▸
          </button>
        )}
        {o.persistence !== "pinned" && (
          <button
            className="primary"
            onClick={() => api.keep(o.id).then(() => obj.reload())}
          >
            Behalten (pin)
          </button>
        )}
        <select
          defaultValue=""
          onChange={(e) => {
            const aid = e.target.value;
            if (!aid) return;
            api.attach(aid, o.id).then(() => setMsg("Zu Kontext hinzugefügt."));
          }}
        >
          <option value="">Zu Kontext hinzufügen…</option>
          {activities.data?.map((c) => (
            <option key={c.activity.id} value={c.activity.id}>{c.activity.title}</option>
          ))}
        </select>
        {msg && <span className="muted small">{msg}</span>}
      </div>

      <Section title="Herkunft / Provenance">
        <ol className="prov">
          {o.provenance.map((p, i) => (
            <li key={i}>
              <strong>{p.action}</strong>
              {p.note ? ` — ${p.note}` : ""}
              {p.source_uri ? <div className="muted small clip">{p.source_uri}</div> : null}
              <div className="muted small">{new Date(p.at).toLocaleString()}</div>
            </li>
          ))}
        </ol>
        <div className="muted small">
          Herkunft bleibt über jeden Übergang erhalten (auch nach „Behalten“) — Invariante #9.
        </div>
      </Section>

      <Section title="Inhalt">
        {isImage ? (
          <img className="preview" src={api.contentUrl(o.id)} alt="" />
        ) : isText ? (
          <TextPreview url={api.contentUrl(o.id)} />
        ) : (
          <div className="muted">Vorschau für {o.content.media_type} nicht implementiert (M0).</div>
        )}
      </Section>
    </div>
  );
}

function TextPreview({ url }: { url: string }) {
  const t = useAsync(() => fetch(url).then((r) => r.text()), [url]);
  if (t.error) return <div className="error">{t.error}</div>;
  return <pre className="textpreview">{t.data ?? "…"}</pre>;
}

function originLabel(o: { kind: string; uri?: string; path?: string }): string {
  if (o.kind === "web" && o.uri) return o.uri;
  if (o.kind === "local" && o.path) return o.path.split("/").pop() ?? o.path;
  return o.kind;
}
