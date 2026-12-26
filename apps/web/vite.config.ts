import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";

import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { defineConfig, type Plugin, transformWithOxc } from "vite";

const SERVICE_WORKER = "worker/service-worker.ts";

function serviceWorker(): Plugin {
  return {
    name: "service-worker",
    apply: "build",
    async generateBundle(_, bundle) {
      const files = JSON.stringify(
        Object.keys(bundle).filter((name) => name.startsWith("assets/")),
      );
      const version = createHash("sha256").update(files).digest("hex").slice(0, 16);
      const { code } = await transformWithOxc(
        await readFile(SERVICE_WORKER, "utf8"),
        SERVICE_WORKER,
      );
      const source = `const VERSION = "${version}";\nconst FILES = ${files};\n${code}`;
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
