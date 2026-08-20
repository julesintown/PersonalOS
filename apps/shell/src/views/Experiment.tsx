import { api } from "../api";
import { Section, useAsync } from "../ui";

export function Experiment() {
  const rep = useAsync(() => api.experiment(), []);
  const r = rep.data as
    | { friction_proxies?: Record<string, number>; totals?: Record<string, number> }
    | null;

  return (
    <div className="detail">
      <h1>Experiment-Report</h1>
      <p className="muted">
        Maschinenlesbarer PersonalOS-Messwert für den Vergleich gegen die Kontroll-Baseline
        (§32/§33). In M0 aus dem Audit-Log abgeleitet — die echte Baseline liegt in
        <code> docs/research/baseline-log.csv</code>.
      </p>

      {r?.totals && (
        <Section title="Bestand">
          <div className="tiles">
            {Object.entries(r.totals).map(([k, v]) => (
              <div className="tile" key={k}>
                <div className="tile-n">{v}</div>
                <div className="tile-l">{k}</div>
              </div>
            ))}
          </div>
        </Section>
      )}

      {r?.friction_proxies && (
        <Section title="Friction-Proxys">
          <div className="tiles">
            {Object.entries(r.friction_proxies).map(([k, v]) => (
              <div className="tile" key={k}>
                <div className="tile-n">{v}</div>
                <div className="tile-l">{k}</div>
              </div>
            ))}
          </div>
        </Section>
      )}

      <Section title="Rohdaten">
        <pre className="textpreview">{rep.data ? JSON.stringify(rep.data, null, 2) : "…"}</pre>
      </Section>
    </div>
  );
}
