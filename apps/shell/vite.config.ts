import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

// The shell holds no canonical state — it talks to personalos-core over HTTP.
// In dev, proxy /v1 to the core daemon so there is no CORS/base-url juggling.
export default defineConfig({
  plugins: [react()],
  server: {
    host: true, // allow access from other devices on the LAN (phone testing)
    port: 5173,
    proxy: {
      "/v1": {
        target: process.env.POS_CORE ?? "http://127.0.0.1:8787",
        changeOrigin: true,
      },
    },
  },
});
