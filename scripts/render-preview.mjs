import { readFileSync, writeFileSync } from "node:fs";
import { Resvg } from "@resvg/resvg-js";

// Outil de prévisualisation pour les propositions d'icône.
// Usage : node scripts/render-preview.mjs <source.svg> <sortie.png> [largeur]
const [source, target, widthArg] = process.argv.slice(2);
if (!source || !target) {
  console.error("Usage : node scripts/render-preview.mjs <source.svg> <sortie.png> [largeur]");
  process.exit(1);
}

const width = Number(widthArg) || 1024;
const svg = readFileSync(source, "utf8");
const resvg = new Resvg(svg, {
  fitTo: { mode: "width", value: width },
  background: "rgba(0,0,0,0)"
});

writeFileSync(target, resvg.render().asPng());
console.log(`Aperçu généré : ${target} (${width}px)`);
