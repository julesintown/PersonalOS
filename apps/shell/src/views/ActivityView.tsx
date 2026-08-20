import { useState } from "react";
import { api, AgentAnswer, PosObject } from "../api";
import { Card, Pill, Section, useAsync, shortId } from "../ui";
import type { Nav } from "../App";

export function ActivityView({ id, nav }: { id: string; nav: Nav }) {
  const activity = useAsync(() => api.activity(id), [id]);
  const allObjects = useAsync(() => api.objects(), []);
  const grants = useAsync(() => api.grants(), []);

  const [prompt, setPrompt] = useState("Fasse die Objekte in diesem Kontext zusammen.");
  const [answer, setAnswer] = useState<AgentAnswer | null>(null);
  const [busy, setBusy] = useState(false);
  const [err, setErr] = useState<string | null>(null);

  if (activity.error) return <div className="error">{activity.error}</div>;
  if (!activity.data) return <div className="muted">lädt…</div>;
  const a = activity.data;
  const memberIds = a.objects.map((m) => m.object_id);
  const memberObjects = (allObjects.data ?? []).filter((o) => memberIds.includes(o.id));

  const hasActivityGrant = (grants.data ?? []).some(
    (g) =>
      g.principal === "agent:default" &&
      g.capability === "objects.read" &&
      g.activity === a.id &&
      g.resource.kind === "activity_objects",
  );

  async function grantReadForActivity() {
    setErr(null);
    try {
      await api.grant({
        principal: "agent:default",
        activity: a.id,
        capability: "objects.read",
        resource: { kind: "activity_objects" },
        risk: "observe",
        duration: { kind: "for_activity" },
      });
      grants.reload();
    } catch (e) {
      setErr(String((e as Error).message));
    }
  }

  async function ask() {
    setBusy(true);
    setErr(null);
    setAnswer(null);
    try {
      setAnswer(await api.ask(prompt, memberIds, a.id));
    } catch (e) {
      setErr(String((e as Error).message));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className="detail">
      <button className="back" onClick={() => nav({ view: "home" })}>← Start</button>
      <div className="row-between">
        <h1>{a.title}</h1>
        <div className="statusctl">
          <Pill kind={a.status === "active" ? "ok" : "muted"}>{a.status}</Pill>
          {a.status !== "closed" ? (
            <button onClick={() => api.setStatus(a.id, "closed").then(() => activity.reload())}>
              Schließen
            </button>
          ) : (
            <button onClick={() => api.setStatus(a.id, "active").then(() => activity.reload())}>
              Wieder öffnen
            </button>
          )}
        </div>
      </div>
      <div className="muted small">
        Kontext-ID <code>{shortId(a.id)}</code>. Wird nach Neustart wiederhergestellt (Test C).
      </div>

      <Section
        title="Agent in diesem Kontext"
        action={
          hasActivityGrant ? (
            <Pill kind="ok">Lese-Grant aktiv</Pill>
          ) : (
            <button className="primary" onClick={grantReadForActivity}>
              objects.read erteilen (für Kontext)
            </button>
          )
        }
      >
        <textarea value={prompt} onChange={(e) => setPrompt(e.target.value)} rows={2} />
        <div className="ask-row">
          <span className="muted small">
            Agent sieht nur Objekte dieses Kontexts, für die ein Grant existiert.
          </span>
          <button className="primary" disabled={busy} onClick={ask}>
            {busy ? "…" : "Fragen"}
          </button>
        </div>
        {answer && (
          <div className="answer">
            <div className="answer-text">{answer.text}</div>
            <div className="answer-meta">
              <Pill kind="ok">gelesen: {answer.used_objects.length}</Pill>{" "}
              {answer.denied_objects.length > 0 && (
                <Pill kind="deny">verweigert: {answer.denied_objects.length}</Pill>
              )}
            </div>
          </div>
        )}
        {err && <div className="error">{err}</div>}
      </Section>

      <Section title={`Objekte im Kontext (${memberObjects.length})`}>
        {memberObjects.length === 0 ? (
          <div className="muted">
            Noch keine. Öffne ein Objekt und füge es über „Zu Kontext hinzufügen“ hinzu.
          </div>
        ) : (
          memberObjects.map((o: PosObject) => (
            <Card key={o.id} onClick={() => nav({ view: "object", id: o.id })}>
              <div className="row-between">
                <span className="clip">{originLabel(o.origin)}</span>
                <Pill kind={o.persistence === "pinned" ? "pin" : "cache"}>{o.persistence}</Pill>
              </div>
            </Card>
          ))
        )}
      </Section>
    </div>
  );
}

function originLabel(o: { kind: string; uri?: string; path?: string }): string {
  if (o.kind === "web" && o.uri) return o.uri;
  if (o.kind === "local" && o.path) return o.path.split("/").pop() ?? o.path;
  return o.kind;
}
