# Identité visuelle — GeoTag

## Concept

L'icône représente le cœur du produit : une **étiquette de carte** (bulle à
pointe) portant un relief de montagne, avec un **point de localisation** à sa
pointe. Le fond sombre et le liseré reprennent l'interface de l'application.

## Palette

| Élément | Couleur |
|---|---|
| Fond haut | `#1c2128` |
| Fond bas | `#0d1117` |
| Liseré | `#30363d` |
| Bulle haut | `#64b5f6` |
| Bulle médian | `#2196f3` |
| Bulle bas | `#1f6feb` |
| Relief | `#ffffff` |
| Point de localisation | `#f44336` |

Les teintes bleues correspondent à la famille Material `Blue` utilisée par le
moteur d'étiquettes ; le rouge du point est le `Red 500` des presets.

## Fichiers

- `assets/geotag-icon.svg` — source vectorielle officielle (1024×1024).
- `assets/geotag-icon.png` — rastérisation 1024×1024 (générée).
- `scripts/render-icon.mjs` — rendu SVG → PNG via `@resvg/resvg-js`.
- `src-tauri/icons/` — jeu complet généré par `tauri icon`.

## Régénération

```bash
npm install
npm run icon
```

La commande :

1. rastérise `assets/geotag-icon.svg` en PNG 1024×1024 ;
2. exécute `tauri icon assets/geotag-icon.png`, qui produit les icônes macOS,
   Windows, Linux, iOS et Android dans `src-tauri/icons/`.

## Règles de modification

- Modifier **uniquement** `assets/geotag-icon.svg`, puis régénérer : ne pas
  éditer les PNG à la main.
- Vérifier la lisibilité à 32×32 px (forme de bulle et point rouge
  reconnaissables).
- Conserver les marges internes : le bundle applique ses propres arrondis sur
  certaines plateformes.
- Ne pas réintroduire l'icône VisuGPS2 : elle n'est qu'un placeholder
  historique, pas l'identité de GeoTag.
