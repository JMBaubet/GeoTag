# GeoTag

Application desktop **Tauri 2** de génération d'étiquettes SVG géolocalisées
pour traces GPS. Le frontend est l'`index.html` historique (HTML/CSS/JS pur,
sans framework), enrichi d'une couche Rust de persistance et de surveillance
de fichiers partagés avec VisuGPS2.

## Fonctionnalités

- Édition d'étiquettes : texte, palette Material Design, icône locale ou
  Material Design Icons (7 000+), variantes **centre / gauche / droite**.
  Le slug de base et le slug complet suivent automatiquement le texte.
- Prévisualisation sur carte Mapbox satellite + terrain 3D (token public requis),
  avec repli procédural hors ligne ; le widget token se masque une fois la
  carte chargée.
- Colonne d'aperçus 20 % : les trois variantes sur damier puis sur fond blanc,
  avec le zoom synchronisé à celui de la carte.
- Enregistrement des **trois variantes** dans le dossier choisi via un
  sélecteur natif, sous l'arborescence partagée
  `.../com.jean-marc.baubet.visugps2/etiquettes` ou ailleurs ; le dernier
  dossier utilisé est mémorisé et proposé par défaut, et un bouton
  **Dossier par défaut** apparaît lorsque le dossier courant sort de
  l'arborescence partagée. Confirmation si des fichiers existent déjà.
- Noms de fichiers structurés :
  `<libellé>__<couleur>__<intensité>__<orientation>.svg`
  (ex. `km-10__light-green__500__left.svg`).
- Écoute des créations/modifications externes par le watcher Rust (événement
  `etiquette-changed`) ; la liste correspondante a été retirée de l'interface
  simplifiée.
- Token Mapbox masqué et non copiable depuis l'interface.
- Mode navigateur conservé : téléchargement Blob, aucune dépendance Tauri.

## Prérequis

| Outil | Version minimale | Remarque |
|---|---|---|
| Node.js | 20 | testé avec Node 22 |
| Rust stable | **1.92** | Tauri 2.13 l'exige ; testé avec 1.100 |
| Xcode Command Line Tools | — | macOS |
| WebView2 | — | Windows |

Le toolchain Rust se met à jour avec `rustup update stable`.

## Démarrage

```bash
npm install
npm run tauri dev
```

Pour ouvrir uniquement l'interface dans un navigateur (sans backend Tauri) :

```bash
npm run dev
# http://localhost:1421
```

## Scripts

| Commande | Rôle |
|---|---|
| `npm run dev` | Serveur Vite (mode navigateur) |
| `npm run build` | Build frontend dans `dist/` |
| `npm run tauri dev` | Application desktop en développement |
| `npm run tauri build` | Bundle de production |
| `npm run icon` | Rastérise `assets/geotag-icon.svg` et régénère `src-tauri/icons/` |

## Structure

```
GeoTag/
├── index.html                  # interface complète (frontend existant enrichi)
├── assets/geotag-icon.svg      # source de l'identité visuelle
├── scripts/render-icon.mjs     # SVG -> PNG 1024 pour Tauri
├── src-tauri/
│   ├── src/lib.rs              # commandes, watcher, validations
│   ├── src/main.rs             # point d'entrée
│   ├── capabilities/default.json
│   ├── tauri.conf.json
│   └── icons/
├── docs/
│   ├── ARCHITECTURE.md         # architecture et flux
│   ├── BRANDING.md             # identité visuelle
│   ├── MAINTENANCE.md          # recettes, tests, dépannage
│   └── CHANGELOG.md
├── package.json
└── vite.config.js
```

## Documentation

- [Architecture système](docs/ARCHITECTURE.md)
- [Identité visuelle](docs/BRANDING.md)
- [Maintenance et tests](docs/MAINTENANCE.md)
- [Journal des versions](docs/CHANGELOG.md)
- [Prompt de reprise pour une nouvelle conversation](docs/AGENT_PROMPT.md)
