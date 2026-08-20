import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import fs from "node:fs";

// The shell holds no canonical state — it talks to personalos-core over HTTP.
// In dev, proxy /v1 to the core daemon. The core requires a bearer token
// (ADR 0017); the proxy injects it *server-side* so the browser/JS never sees
// it and a malicious page cannot read it. The token file is written by the core
// on first run into its data dir.
function readToken(): string {
  const candidates = [
    process.env.POS_DATA_DIR ? `${process.env.POS_DATA_DIR}/.token` : null,
    "../../data/.token", // repo-root data dir (cwd is apps/shell)
    "./data/.token",
  ].filter(Boolean) as string[];
  for (const p of candidates) {
    try {
      const t = fs.readFileSync(p, "utf8").trim();
      if (t) return t;
    } catch {
      /* try next */
    }
  }
  return "";
}

let cachedToken = "";
function token(): string {
  if (!cachedToken) cachedToken = readToken();
  return cachedToken;
}

export default defineConfig({
  plugins: [react()],
  server: {
    host: true, // allow access from other devices on the LAN (phone testing)
    port: 5173,
    proxy: {
      "/v1": {
        target: process.env.POS_CORE ?? "http://127.0.0.1:8787",
        changeOrigin: true,
        configure: (proxy) => {
          proxy.on("proxyReq", (proxyReq) => {
            const t = token();
            if (t) proxyReq.setHeader("authorization", `Bearer ${t}`);
          });
        },
      },
    },
  },
});
