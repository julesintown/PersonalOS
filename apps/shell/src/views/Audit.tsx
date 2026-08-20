import { api } from "../api";
import { Pill, useAsync, shortId, timeAgo } from "../ui";
import type { Nav } from "../App";

const KIND: Record<string, string> = {
  "capability.deny": "deny",
  "capability.allow": "ok",
  "capability.grant": "ok",
  "capability.revoke": "muted",
  "agent.answer": "risk",
  "object.pin": "pin",
  "object.import": "cache",
  "object.open_remote": "cache",
};

export function Audit({ nav }: { nav: Nav }) {
  const events = useAsync(() => api.events(), []);

  return (
    <div className="detail">
      <button className="back" onClick={() => nav({ view: "home" })}>← Start</button>
      <h1>Verlauf / Audit</h1>
      <p className="muted">
        Jede zustandsändernde Aktion ist einsehbar (§30). Agent-Aktionen sind besonders sichtbar.
      </p>
      <table className="audit">
        <thead>
          <tr><th>Zeit</th><th>Ereignis</th><th>Akteur</th><th>Objekt</th><th>OK?</th></tr>
        </thead>
        <tbody>
          {events.data?.map((e) => (
            <tr key={e.id}>
              <td className="muted">vor {timeAgo(e.created_at)}</td>
              <td><Pill kind={KIND[e.event_type] ?? "default"}>{e.event_type}</Pill></td>
              <td className="muted">{e.principal ?? "—"}</td>
              <td className="muted">{e.object ? shortId(e.object) : "—"}</td>
              <td>{e.user_confirmed ? "✓" : ""}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
