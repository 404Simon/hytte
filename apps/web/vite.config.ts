import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";

import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { defineConfig, type Plugin, transformWithOxc } from "vite";

const SERVICE_WORKER = "worker/service-worker.ts";

async function buildServiceWorker(version: string, files: string[]): Promise<string> {
  const source = await readFile(SERVICE_WORKER, "utf8");
  const { code } = await transformWithOxc(source, SERVICE_WORKER);
  return `const VERSION = "${version}";\nconst FILES = ${JSON.stringify(files)};\n${code}`;
}

function serviceWorker(): Plugin {
  return {
    name: "service-worker",
    configureServer({ middlewares }) {
      middlewares.use("/service-worker.js", (_, response, next) => {
        buildServiceWorker("dev", []).then((source) => {
          response.setHeader("content-type", "text/javascript");
          response.end(source);
        }, next);
      });
    },
    async generateBundle(_, bundle) {
      const files = Object.keys(bundle).filter((name) => name.startsWith("assets/"));
      const version = createHash("sha256").update(files.join()).digest("hex").slice(0, 16);
      const source = await buildServiceWorker(version, files);
      this.emitFile({ type: "asset", fileName: "service-worker.js", source });
    },
  };
}

export default defineConfig({
  plugins: [react(), tailwindcss(), serviceWorker()],
  build: {
    assetsInlineLimit: 0,
    cssTarget: ["chrome123", "edge123", "firefox120", "safari17.5"],
  },
  server: {
    fs: { allow: ["../.."] },
    proxy: { "/api": "http://localhost:4800" },
  },
});
