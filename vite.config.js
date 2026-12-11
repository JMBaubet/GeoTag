import { defineConfig } from "vite";

// Configuration Vite minimale : l'interface GeoTag est un unique index.html
// à la racine du projet, sans framework ni dépendance JS runtime.
export default defineConfig({
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: {
      // Tauri recompile son propre crate : inutile de déclencher HMR dessus.
      ignored: ["**/src-tauri/**"]
    }
  },
  envPrefix: ["VITE_", "TAURI_"],
  build: {
    // Cibles alignées sur les WebView embarquées par Tauri 2.
    target: process.env.TAURI_ENV_PLATFORM === "windows" ? "chrome105" : "safari13",
    minify: process.env.TAURI_ENV_DEBUG ? false : "esbuild",
    sourcemap: !!process.env.TAURI_ENV_DEBUG
  }
});
