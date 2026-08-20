// Typed client for personalos-core. The shell is a *view*: it never stores
// canonical state, it asks the core (briefing §6, §7).

const BASE = "/v1";

export type Persistence = "reference" | "cached" | "pinned";
export type ControlState = "user_controlled" | "external";

export interface ProvenanceEntry {
  at: string;
  action: string;
  note?: string | null;
  source_uri?: string | null;
}

export interface PosObject {
  id: string;
  object_type: string;
  created_at: string;
  updated_at: string;
  origin: { kind: string; uri?: string; path?: string };
  control: ControlState;
  persistence: Persistence;
  content: { media_type: string; blob_ref?: string | null; size_bytes?: number | null };
  provenance: ProvenanceEntry[];
  tags: string[];
}

export interface Activity {
  id: string;
  title: string;
  status: "active" | "dormant" | "closed";
  created_at: string;
  updated_at: string;
  objects: { object_id: string; role?: string | null }[];
}

export interface ContinueItem {
  activity: Activity;
  object_count: number;
}

export interface Grant {
  id: string;
  principal: string;
  activity?: string | null;
  capability: string;
  resource: { kind: string; id?: string };
  risk: string;
  duration: { kind: string; at?: string };
}

export interface EventRow {
  id: number;
  event_type: string;
  principal?: string | null;
  activity?: string | null;
  object?: string | null;
  user_confirmed: boolean;
  payload: unknown;
  created_at: string;
}

export interface AgentAnswer {
  text: string;
  provider: string;
  used_objects: string[];
  denied_objects: string[];
}

async function req<T>(path: string, opts?: RequestInit): Promise<T> {
  const res = await fetch(BASE + path, {
    headers: { "content-type": "application/json" },
    ...opts,
  });
  if (!res.ok) {
    const body = await res.json().catch(() => ({ error: res.statusText }));
    throw new Error(body.error ?? `HTTP ${res.status}`);
  }
  return res.json() as Promise<T>;
}

export const api = {
  objects: () => req<PosObject[]>("/objects"),
  object: (id: string) => req<PosObject>(`/objects/${encodeURIComponent(id)}`),
  importLocal: (path: string) =>
    req<PosObject>("/objects/import-local", { method: "POST", body: JSON.stringify({ path }) }),
  importUpload: async (file: File): Promise<PosObject> => {
    const fd = new FormData();
    fd.append("file", file, file.name);
    const res = await fetch(BASE + "/objects/import-upload", { method: "POST", body: fd });
    if (!res.ok) {
      const b = await res.json().catch(() => ({ error: res.statusText }));
      throw new Error(b.error ?? `HTTP ${res.status}`);
    }
    return res.json() as Promise<PosObject>;
  },
  openRemote: (uri: string) =>
    req<PosObject>("/objects/open-remote", { method: "POST", body: JSON.stringify({ uri }) }),
  keep: (id: string) =>
    req<PosObject>(`/objects/${encodeURIComponent(id)}/keep`, { method: "POST" }),
  contentUrl: (id: string) => `${BASE}/objects/${encodeURIComponent(id)}/content`,

  activities: () => req<ContinueItem[]>("/activities"),
  activity: (id: string) => req<Activity>(`/activities/${encodeURIComponent(id)}`),
  startActivity: (title: string) =>
    req<Activity>("/activities", { method: "POST", body: JSON.stringify({ title }) }),
  attach: (id: string, object_id: string, role?: string) =>
    req<Activity>(`/activities/${encodeURIComponent(id)}/attach`, {
      method: "POST",
      body: JSON.stringify({ object_id, role }),
    }),
  setStatus: (id: string, status: Activity["status"]) =>
    req<Activity>(`/activities/${encodeURIComponent(id)}/status`, {
      method: "POST",
      body: JSON.stringify({ status }),
    }),

  grants: () => req<Grant[]>("/capabilities"),
  grant: (body: unknown) =>
    req<Grant>("/capabilities/grant", { method: "POST", body: JSON.stringify(body) }),
  revoke: (id: string) =>
    req<{ revoked: string }>(`/capabilities/${encodeURIComponent(id)}/revoke`, { method: "POST" }),

  ask: (prompt: string, objects: string[], activity?: string) =>
    req<AgentAnswer>("/agent/ask", {
      method: "POST",
      body: JSON.stringify({ prompt, objects, activity }),
    }),

  events: () => req<EventRow[]>("/events"),
  experiment: () => req<Record<string, unknown>>("/experiment/export"),
};
