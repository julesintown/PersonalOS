import { api } from "../api";
import { Card, Pill, Section, useAsync, shortId } from "../ui";
import type { Nav } from "../App";

export function Permissions({ nav }: { nav: Nav }) {
  const grants = useAsync(() => api.grants(), []);

  return (
    <div className="detail">
      <button className="back" onClick={() => nav({ view: "home" })}>← Start</button>
      <h1>Berechtigungen</h1>
      <p className="muted">
        Jede Agent-Aktion wird hier geprüft, bevor sie läuft. Fehlt ein passender Grant, ist die
        Antwort Verweigerung — erzwungen vom Broker, nicht vom Prompt (§13, §15).
      </p>

      <Section title={`Aktive Grants (${grants.data?.length ?? 0})`}>
        {grants.data && grants.data.length > 0 ? (
          grants.data.map((g) => (
            <Card key={g.id}>
              <div className="row-between">
                <div>
                  <strong>{g.capability}</strong>{" "}
                  <span className="muted">→ {g.principal}</span>
                </div>
                <Pill kind="risk">{g.risk}</Pill>
              </div>
              <div className="muted small">
                Umfang: {g.resource.kind === "object" ? `Objekt ${shortId(g.resource.id ?? "")}` : "Kontext-Objekte"}
                {" · "}Dauer: {g.duration.kind}
                {g.activity ? ` · Kontext ${shortId(g.activity)}` : ""}
              </div>
              <button className="danger small" onClick={() => api.revoke(g.id).then(() => grants.reload())}>
                Widerrufen
              </button>
            </Card>
          ))
        ) : (
          <div className="muted">
            Keine Grants. Der Agent kann derzeit kein Objekt lesen. Erteile Grants im Kontext-View.
          </div>
        )}
      </Section>
    </div>
  );
}
