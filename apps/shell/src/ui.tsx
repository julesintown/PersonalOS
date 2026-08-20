// Small shared UI atoms + a tiny async-data hook. No state library: the shell
// is a thin view over the core.
import { useCallback, useEffect, useState, type ReactNode } from "react";

export function Pill({ kind, children }: { kind?: string; children: ReactNode }) {
  return <span className={`pill pill-${kind ?? "default"}`}>{children}</span>;
}

export function Card(props: {
  onClick?: () => void;
  selected?: boolean;
  children: ReactNode;
}) {
  return (
    <div
      className={`card${props.onClick ? " card-click" : ""}${props.selected ? " card-sel" : ""}`}
      onClick={props.onClick}
    >
      {props.children}
    </div>
  );
}

export function Section({ title, action, children }: {
  title: string;
  action?: ReactNode;
  children: ReactNode;
}) {
  return (
    <section className="section">
      <div className="section-head">
        <h2>{title}</h2>
        {action}
      </div>
      {children}
    </section>
  );
}

/** Load async data, expose { data, error, loading, reload }. */
export function useAsync<T>(fn: () => Promise<T>, deps: unknown[] = []) {
  const [data, setData] = useState<T | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);

  const run = useCallback(() => {
    setLoading(true);
    fn()
      .then((d) => {
        setData(d);
        setError(null);
      })
      .catch((e) => setError(String(e.message ?? e)))
      .finally(() => setLoading(false));
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, deps);

  useEffect(run, [run]);
  return { data, error, loading, reload: run };
}

export function shortId(id: string) {
  const p = id.split(":");
  const tail = p[p.length - 1] ?? id;
  return `${p.length > 1 ? p[0] + ":" : ""}${tail.slice(0, 8)}`;
}

export function timeAgo(iso: string) {
  const d = new Date(iso).getTime();
  const s = Math.max(1, Math.round((Date.now() - d) / 1000));
  if (s < 60) return `${s}s`;
  if (s < 3600) return `${Math.round(s / 60)}min`;
  if (s < 86400) return `${Math.round(s / 3600)}h`;
  return `${Math.round(s / 86400)}d`;
}
