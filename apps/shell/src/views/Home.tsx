import { useRef, useState, type ChangeEvent } from "react";
import { api, AgentAnswer, PosObject } from "../api";
import { Card, Pill, Section, useAsync, shortId, timeAgo } from "../ui";
import type { Nav } from "../App";

function greeting() {
  const h = new Date().getHours();
  if (h < 5) return "gute nacht";
  if (h < 11) return "guten morgen";
  if (h < 18) return "guten tag";
  return "guten abend";
}

export function Home({ nav }: { nav: Nav }) {
  const objects = useAsync(() => api.objects(), []);
  const activities = useAsync(() => api.activities(), []);

  const [selected, setSelected] = useState<Set<string>>(new Set());
  const [prompt, setPrompt] = useState("");
  const [answer, setAnswer] = useState<AgentAnswer | null>(null);
  const [pendingDenied, setPendingDenied] = useState<string[]>([]);
  const [busy, setBusy] = useState(false);
  const [err, setErr] = useState<string | null>(null);

  const [url, setUrl] = useState("");
  const [newActivity, setNewActivity] = useState("");
  const fileInput = useRef<HTMLInputElement>(null);

  function toggle(id: string) {
    setSelected((s) => {
      const n = new Set(s);
      n.has(id) ? n.delete(id) : n.add(id);
      return n;
    });
  }

  async function ask(objs: string[]) {
    setBusy(true);
    setErr(null);
    setAnswer(null);
    setPendingDenied([]);
    try {
      const a = await api.ask(prompt, objs);
      setAnswer(a);
      // If the broker denied some objects, offer a one-click grant right here.
      if (a.denied_objects.length > 0) setPendingDenied(a.denied_objects);
    } catch (e) {
      setErr(String((e as Error).message));
    } finally {
      setBusy(false);
    }
  }

  // Grant objects.read on the denied objects, then retry the same question.
  async function authorizeAndRetry(duration: "once" | "always") {
    setBusy(true);
    setErr(null);
    try {
      for (const id of pendingDenied) {
        await api.grant({
          principal: "agent:default",
          capability: "objects.read",
          resource: { kind: "object", id },
          risk: "observe",
          duration: { kind: duration },
        });
      }
      const retryIds = [...selected];
      setPendingDenied([]);
      await ask(retryIds);
    } catch (e) {
      setErr(String((e as Error).message));
      setBusy(false);
    }
  }

  async function guard(fn: () => Promise<unknown>) {
    setErr(null);
    try {
      await fn();
      objects.reload();
      activities.reload();
    } catch (e) {
      setErr(String((e as Error).message));
    }
  }

  async function openUrl() {
    if (!url.trim()) return;
    setErr(null);
    try {
      const o = await api.openRemote(url);
      setUrl("");
      objects.reload();
      nav({ view: "surface", id: o.id }); // open the site as a surface right away
    } catch (e) {
      setErr(String((e as Error).message));
    }
  }

  async function onPickFile(e: ChangeEvent<HTMLInputElement>) {
    const f = e.target.files?.[0];
    if (f) await guard(() => api.importUpload(f));
    if (fileInput.current) fileInput.current.value = "";
  }

  return (
    <div className="home">
      <p className="prompt"><b>os@local:~$</b> whoami &amp;&amp; ls ~/context</p>
      <h1 className="greet">{greeting()}<span className="cursor">▮</span></h1>

      {/* Ask — intent first (§31) */}
      <div className="ask">
        <div className="ask-label">was möchtest du tun? (der agent liest nur ausgewählte objekte)</div>
        <textarea
          value={prompt}
          onChange={(e) => setPrompt(e.target.value)}
          placeholder="frag den agenten etwas über die markierten objekte…"
          rows={2}
        />
        <div className="ask-row">
          <span className="muted small">
            {selected.size === 0
              ? "› noch nichts markiert — unten Objekte ankreuzen"
              : `› ${selected.size} objekt(e) markiert`}
          </span>
          <button className="primary" disabled={busy || !prompt.trim() || selected.size === 0} onClick={() => ask([...selected])}>
            {busy ? "…" : "fragen ▸"}
          </button>
        </div>

        {/* Inline permission request (two-phase authorize, Appendix C) */}
        {pendingDenied.length > 0 && (
          <div className="perm">
            <h4>⚠ berechtigung erforderlich</h4>
            <div className="small muted">
              Der Agent möchte {pendingDenied.length} Objekt(e) lesen. Der Capability-Broker hat sie
              blockiert, weil noch kein <code>objects.read</code>-Grant existiert. Du entscheidest:
            </div>
            <ul>
              {pendingDenied.map((id) => <li key={id}><code>{shortId(id)}</code></li>)}
            </ul>
            <div className="perm-actions">
              <button className="primary small" onClick={() => authorizeAndRetry("once")}>einmal erlauben &amp; fragen</button>
              <button className="small" onClick={() => authorizeAndRetry("always")}>immer erlauben</button>
              <button className="ghost small" onClick={() => setPendingDenied([])}>ablehnen</button>
            </div>
          </div>
        )}

        {answer && (
          <div className="answer">
            <div className="answer-text">{answer.text}</div>
            <div className="answer-meta">
              <Pill kind="ok">gelesen {answer.used_objects.length}</Pill>
              {answer.denied_objects.length > 0 && <Pill kind="deny">verweigert {answer.denied_objects.length}</Pill>}
              <span className="muted small">via {answer.provider}</span>
            </div>
          </div>
        )}
        {err && <div className="error">{err}</div>}
      </div>

      {/* Bring things in — no download workflow (§10) */}
      <div className="intake">
        <div className="intake-item">
          <input placeholder="url öffnen → surface" value={url} onChange={(e) => setUrl(e.target.value)}
                 onKeyDown={(e) => e.key === "Enter" && openUrl()} />
          <button disabled={!url.trim()} onClick={openUrl}>öffnen</button>
        </div>
        <div className="intake-item">
          <input placeholder="neuer kontext (z. B. „japan-reise“)" value={newActivity} onChange={(e) => setNewActivity(e.target.value)} />
          <button disabled={!newActivity.trim()} onClick={() => guard(() => api.startActivity(newActivity)).then(() => setNewActivity(""))}>start</button>
        </div>
        <div className="intake-item">
          <input ref={fileInput} type="file" onChange={onPickFile} style={{ display: "none" }} />
          <button className="ghost" style={{ width: "100%" }} onClick={() => fileInput.current?.click()}>＋ datei importieren</button>
        </div>
      </div>

      <div className="columns">
        <Section title="weitermachen">
          {activities.data && activities.data.length > 0 ? (
            activities.data.map((c) => (
              <Card key={c.activity.id} onClick={() => nav({ view: "activity", id: c.activity.id })}>
                <div className="row-between">
                  <strong>{c.activity.title}</strong>
                  <Pill kind={c.activity.status === "active" ? "ok" : "muted"}>{c.activity.status}</Pill>
                </div>
                <div className="muted small">{c.object_count} objekt(e) · vor {timeAgo(c.activity.updated_at)}</div>
              </Card>
            ))
          ) : (
            <div className="muted small">kein kontext. oben einen starten.</div>
          )}
        </Section>

        <Section title="zuletzt">
          {objects.data && objects.data.length > 0 ? (
            objects.data.map((o: PosObject) => (
              <Card key={o.id} selected={selected.has(o.id)}>
                <div className="row-between">
                  <label className="sel">
                    <input type="checkbox" checked={selected.has(o.id)} onChange={() => toggle(o.id)} />
                    <span className="clip" onClick={() => nav(o.origin.kind === "web" ? { view: "surface", id: o.id } : { view: "object", id: o.id })}>{originLabel(o.origin)}</span>
                  </label>
                  <Pill kind={o.persistence === "pinned" ? "pin" : o.persistence === "cached" ? "cache" : "muted"}>{o.persistence}</Pill>
                </div>
                <div className="muted small">{o.content.media_type} · {o.control} · {shortId(o.id)}</div>
              </Card>
            ))
          ) : (
            <div className="muted small">keine objekte. url öffnen oder datei importieren.</div>
          )}
        </Section>
      </div>

      <Section title="verfügbare fähigkeiten">
        <div className="caps"><Pill>web</Pill><Pill>dateien</Pill><Pill>notizen</Pill><Pill>agent</Pill></div>
      </Section>
    </div>
  );
}

function originLabel(o: { kind: string; uri?: string; path?: string }): string {
  if (o.kind === "web" && o.uri) return o.uri;
  if (o.kind === "local" && o.path) return o.path.split("/").pop() ?? o.path;
  return o.kind;
}
