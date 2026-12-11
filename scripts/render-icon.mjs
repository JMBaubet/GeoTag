import { readFileSync, writeFileSync } from "node:fs";
import { Resvg } from "@resvg/resvg-js";

// Rastérise la source vectorielle officielle en PNG 1024×1024.
// `npm run icon` enchaîne ensuite `tauri icon` pour générer tous les formats.
const source = new URL("../assets/geotag-icon.svg", import.meta.url);
const target = new URL("../assets/geotag-icon.png", import.meta.url);

const svg = readFileSync(source, "utf8");
const resvg = new Resvg(svg, {
  fitTo: { mode: "width", value: 1024 },
  background: "rgba(0,0,0,0)"
});
const png = resvg.render().asPng();

writeFileSync(target, png);
console.log(`Icône générée : ${target.pathname} (1024×1024)`);
