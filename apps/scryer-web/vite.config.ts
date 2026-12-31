import { defineConfig, type Plugin, type Rolldown } from "vite";
import babel from "@rolldown/plugin-babel";
import react, { reactCompilerPreset } from "@vitejs/plugin-react";
import { readFileSync } from "node:fs";
import { constants as zlibConstants } from "node:zlib";
import { compression, defineAlgorithm } from "vite-plugin-compression2";
import {
  decodeRgbaPng,
  drawStartupImage,
  parseHexColor,
  STARTUP_IMAGES,
} from "./lib/pwa/startup-images.ts";

const DEV_PROXY_TARGET =
  process.env.SCRYER_DEV_PROXY_TARGET?.trim() || "http://127.0.0.1:8080";
const DEV_WATCH_USE_POLLING =
  process.env.SCRYER_VITE_USE_POLLING?.trim() === "true";
const DEV_WATCH_POLL_INTERVAL = Number.parseInt(
  process.env.SCRYER_VITE_POLL_INTERVAL_MS?.trim() || "250",
  10,
);

/**
 * Whether the `vite` command started this process. The tests create servers
 * from this config too, without a port of their own, and must never write to
 * the folder a running dev server serves its dependencies from.
 */
function startedByViteCommand(): boolean {
  return /[\\/]vite(\.[cm]?js)?$/.test(process.argv[1] ?? "");
}

/** The port this dev server was asked for, which no other server can share. */
function devServerPort(): string {
  const args = process.argv;
  const at = args.findIndex(
    (arg) => arg === "--port" || arg.startsWith("--port="),
  );
  if (at < 0) return "3000";
  const value = args[at].includes("=")
    ? args[at].slice("--port=".length)
    : args[at + 1];
  return /^\d+$/.test(value ?? "") ? value! : "3000";
}

/** Modules whose chunks are downloaded on first use, not ahead of time. */
const ON_DEMAND_ONLY_MODULES = [
  "/components/containers/api-explorer-container.tsx",
];

/**
 * The script and style files needed only by the on-demand modules: every
 * chunk that no entry reaches without going through one of them, plus the
 * styles only those chunks import.
 */
function onDemandOnlyFiles(bundle: Rolldown.OutputBundle): Set<string> {
  const chunks = new Map<string, Rolldown.OutputChunk>();
  for (const output of Object.values(bundle)) {
    if (output.type === "chunk") {
      chunks.set(output.fileName, output);
    }
  }
  const isOnDemandRoot = (chunk: Rolldown.OutputChunk) =>
    ON_DEMAND_ONLY_MODULES.some((suffix) =>
      (chunk.facadeModuleId ?? "").endsWith(suffix),
    );

  const reached = new Set<string>();
  const queue: string[] = [];
  for (const chunk of chunks.values()) {
    if (chunk.isEntry && !isOnDemandRoot(chunk)) {
      reached.add(chunk.fileName);
      queue.push(chunk.fileName);
    }
  }
  for (let next = queue.pop(); next !== undefined; next = queue.pop()) {
    const chunk = chunks.get(next);
    if (!chunk) {
      continue;
    }
    for (const fileName of [...chunk.imports, ...chunk.dynamicImports]) {
      const imported = chunks.get(fileName);
      if (imported && !isOnDemandRoot(imported) && !reached.has(fileName)) {
        reached.add(fileName);
        queue.push(fileName);
      }
    }
  }

  const styles = (chunk: Rolldown.OutputChunk) =>
    (chunk as { viteMetadata?: { importedCss?: Set<string> } }).viteMetadata
      ?.importedCss ?? new Set<string>();
  const keptStyles = new Set<string>();
  for (const fileName of reached) {
    const chunk = chunks.get(fileName);
    if (chunk) {
      for (const style of styles(chunk)) {
        keptStyles.add(style);
      }
    }
  }
  const onDemand = new Set<string>();
  for (const chunk of chunks.values()) {
    if (reached.has(chunk.fileName)) {
      continue;
    }
    onDemand.add(chunk.fileName);
    for (const style of styles(chunk)) {
      if (!keptStyles.has(style)) {
        onDemand.add(style);
      }
    }
  }
  return onDemand;
}

/**
 * Writes `sw-precache.json`, the list of build chunks the service worker
 * downloads in the background so lazy routes still load when the network
 * drops. Locale dictionaries are left out: a page only needs its own, and the
 * service worker caches that one when the page loads it. The API explorer is
 * left out too: its editor is a large part of the build and most people never
 * open it, so its chunks are downloaded when it is first opened. `files` lists
 * every built asset so the service worker can drop cached files from older
 * builds.
 */
function serviceWorkerPrecacheManifest(): Plugin {
  return {
    name: "scryer-sw-precache-manifest",
    apply: "build",
    generateBundle(_options, bundle) {
      const precache: string[] = [];
      const files: string[] = [];
      const onDemand = onDemandOnlyFiles(bundle);
      for (const output of Object.values(bundle)) {
        if (!output.fileName.startsWith("assets/")) {
          continue;
        }
        files.push(output.fileName);
        const isScriptOrStyle =
          output.type === "chunk" || output.fileName.endsWith(".css");
        const isLocale =
          output.type === "chunk" &&
          /\/locales\//.test(output.facadeModuleId ?? "");
        if (isScriptOrStyle && !isLocale && !onDemand.has(output.fileName)) {
          precache.push(output.fileName);
        }
      }
      this.emitFile({
        type: "asset",
        fileName: "sw-precache.json",
        source: JSON.stringify({
          version: 1,
          precache: precache.sort(),
          files: files.sort(),
        }),
      });
    },
  };
}

/**
 * Draws the iOS start screens from the app icon on the manifest's background
 * color, and links them from the page.
 */
function appleStartupImages(): Plugin {
  const publicFile = (name: string) =>
    readFileSync(new URL(`./public/${name}`, import.meta.url));
  return {
    name: "scryer-apple-startup-images",
    apply: "build",
    transformIndexHtml: () =>
      STARTUP_IMAGES.map((image) => ({
        tag: "link",
        attrs: {
          rel: "apple-touch-startup-image",
          media: image.media,
          href: `./${image.fileName}`,
        },
        injectTo: "head",
      })),
    generateBundle() {
      const icon = decodeRgbaPng(publicFile("scryer-icon-512.png"));
      const manifest = JSON.parse(
        publicFile("manifest.json").toString("utf8"),
      ) as { background_color: string };
      const background = parseHexColor(manifest.background_color);
      for (const image of STARTUP_IMAGES) {
        this.emitFile({
          type: "asset",
          fileName: image.fileName,
          source: drawStartupImage(image, icon, background),
        });
      }
    },
  };
}

/**
 * Turns dependency prebundling off for servers the tests create. They render
 * on the server only, which never reads the browser bundles, and test files
 * run at once: writing those bundles into one shared folder made them delete
 * each other's. A plugin, listed last, because other plugins add dependencies
 * of their own to the list, and one entry is enough to start a prebundle.
 */
function skipPrebundleInTests(): Plugin {
  return {
    name: "scryer-skip-prebundle-in-tests",
    apply: () => !startedByViteCommand(),
    enforce: "post",
    config(config) {
      config.optimizeDeps = { noDiscovery: true, include: [] };
    },
  };
}

export default defineConfig(({ command, mode }) => ({
  base: command === "serve" ? "/" : "./",
  // Each dev server prebundles into its own folder. Servers sharing one
  // replace each other's dependencies mid-session, and pages fail with
  // "Failed to fetch dynamically imported module".
  cacheDir:
    command === "serve"
      ? startedByViteCommand()
        ? `node_modules/.vite/dev-${devServerPort()}`
        : "node_modules/.vite/embedded"
      : "node_modules/.vite",
  plugins: [
    react(),
    serviceWorkerPrecacheManifest(),
    appleStartupImages(),
    ...(mode === "production"
      ? [babel({ presets: [reactCompilerPreset()] })]
      : []),
    compression({
      include: /\.(js|css|svg|webmanifest|json)$/i,
      exclude: /service-worker\.js$/,
      algorithms: [
        defineAlgorithm("brotliCompress", {
          params: {
            [zlibConstants.BROTLI_PARAM_QUALITY]: 11,
          },
        }),
      ],
      skipIfLargerOrEqual: false,
    }),
    skipPrebundleInTests(),
  ],
  resolve: {
    alias: {
      "@": import.meta.dirname,
    },
  },
  // This dependency is first reached through lazy media routes. Prebundle it at
  // startup so Vite does not replace its optimized URL while a route is loading.
  optimizeDeps: {
    include: [
      "@tanstack/react-virtual",
      // Worker-only imports are not discovered through the excluded setup module.
      // Prebundle their CommonJS dependencies before the GraphQL worker starts.
      "graphql-language-service",
      "picomatch-browser",
      // The code editor is lazy-loaded, and Vite otherwise finds CodeMirror
      // only when the editor first opens. The re-bundle that follows changes
      // every CodeMirror URL, so a page that already loaded fails its import
      // with "Failed to fetch dynamically imported module".
      "@codemirror/autocomplete",
      "@codemirror/commands",
      "@codemirror/lang-go",
      "@codemirror/lang-javascript",
      "@codemirror/lang-python",
      "@codemirror/language",
      "@codemirror/legacy-modes/mode/javascript",
      "@codemirror/legacy-modes/mode/powershell",
      "@codemirror/legacy-modes/mode/shell",
      "@codemirror/legacy-modes/mode/xml",
      "@codemirror/lint",
      "@codemirror/state",
      "@codemirror/theme-one-dark",
      "@codemirror/view",
    ],
    // Worker query imports need Vite's worker transform, not dependency prebundling.
    exclude: ["graphiql/setup-workers/vite"],
  },
  envPrefix: "SCRYER_",
  build: {
    target: "es2022",
    outDir: "dist",
    manifest: true,
    sourcemap: false,
  },
  server: {
    port: 3000,
    // Everything below is forwarded to a backend that trusts this machine, so
    // other devices get in only through an explicit `--host`.
    host: "127.0.0.1",
    watch: DEV_WATCH_USE_POLLING
      ? {
          usePolling: true,
          interval: Number.isFinite(DEV_WATCH_POLL_INTERVAL)
            ? DEV_WATCH_POLL_INTERVAL
            : 250,
        }
      : undefined,
    proxy: {
      "/graphql": {
        target: DEV_PROXY_TARGET,
        changeOrigin: true,
        ws: true,
      },
      "/authless-client": {
        target: DEV_PROXY_TARGET,
        changeOrigin: true,
      },
      "/.well-known/oauth-authorization-server": {
        target: DEV_PROXY_TARGET,
        changeOrigin: false,
      },
      "/oauth/authorize/decision": {
        target: DEV_PROXY_TARGET,
        changeOrigin: true,
      },
      "/oauth/token": {
        target: DEV_PROXY_TARGET,
        changeOrigin: true,
      },
      "/oauth/revoke": {
        target: DEV_PROXY_TARGET,
        changeOrigin: true,
      },
      "/health": {
        target: DEV_PROXY_TARGET,
        changeOrigin: true,
      },
      "/admin": {
        target: DEV_PROXY_TARGET,
        changeOrigin: true,
      },
      "/backups": {
        target: DEV_PROXY_TARGET,
        changeOrigin: true,
      },
      "/api": {
        target: DEV_PROXY_TARGET,
        changeOrigin: true,
      },
      "/images": {
        target: DEV_PROXY_TARGET,
        changeOrigin: true,
      },
    },
  },
}));
