import { useState } from "react";
import { Home } from "./views/Home";
import { ObjectView } from "./views/ObjectView";
import { SurfaceView } from "./views/SurfaceView";
import { ActivityView } from "./views/ActivityView";
import { Permissions } from "./views/Permissions";
import { Audit } from "./views/Audit";
import { Experiment } from "./views/Experiment";

export type Route =
  | { view: "home" }
  | { view: "object"; id: string }
  | { view: "surface"; id: string }
  | { view: "activity"; id: string }
  | { view: "permissions" }
  | { view: "audit" }
  | { view: "experiment" };

export type Nav = (r: Route) => void;

function routeFromHash(): Route {
  const withId = location.hash.match(/^#\/(surface|object|activity)\/(.+)$/);
  if (withId) return { view: withId[1] as "surface" | "object" | "activity", id: decodeURIComponent(withId[2]) };
  const plain = location.hash.replace(/^#\//, "");
  if (plain === "permissions" || plain === "audit" || plain === "experiment") return { view: plain };
  return { view: "home" };
}

export function App() {
  const [route, setRoute] = useState<Route>(routeFromHash());
  const nav: Nav = (r) => setRoute(r);

  return (
    <div className="scene">
      <div className="terminal">
        <div className="titlebar">
          <span className="dot red" />
          <span className="dot yellow" />
          <span className="dot green" />
          <button className="brand" onClick={() => nav({ view: "home" })}>
            personalOS
          </button>
          <span className="host">os@local:~</span>
          <span className="spacer" />
          <nav className="topnav">
            <button onClick={() => nav({ view: "home" })} data-on={route.view === "home"}>start</button>
            <button onClick={() => nav({ view: "permissions" })} data-on={route.view === "permissions"}>grants</button>
            <button onClick={() => nav({ view: "audit" })} data-on={route.view === "audit"}>audit</button>
            <button onClick={() => nav({ view: "experiment" })} data-on={route.view === "experiment"}>experiment</button>
          </nav>
        </div>

        <div className="screen">
          {route.view === "home" && <Home nav={nav} />}
          {route.view === "object" && <ObjectView id={route.id} nav={nav} />}
          {route.view === "surface" && <SurfaceView id={route.id} nav={nav} />}
          {route.view === "activity" && <ActivityView id={route.id} nav={nav} />}
          {route.view === "permissions" && <Permissions nav={nav} />}
          {route.view === "audit" && <Audit nav={nav} />}
          {route.view === "experiment" && <Experiment />}
        </div>

        <div className="statusline">
          <span>objects · activities · capabilities · agent</span>
          <span>no app owns your data</span>
        </div>
      </div>
    </div>
  );
}
