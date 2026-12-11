# Identité visuelle — GeoTag

## Concept

Étiquette de carte stylisée en **ligne néon** : une bulle à pointe, un relief
montagneux à l'intérieur et un point de localisation à la pointe. Le fond bleu
nuit, le dégradé orange → rouge et le halo lumineux reprennent la palette de
l'icône VisuGPS de référence, tout en conservant le principe GeoTag.

## Palette

| Élément | Couleur |
|---|---|
| Fond haut | `#242f40` |
| Fond médian | `#1b2431` |
| Fond bas | `#141a23` |
| Liseré | `#33405a` |
| Néon 1 (gauche) | `#ffa11a` |
| Néon 2 | `#ff7a18` |
| Néon 3 | `#ff4a24` |
| Néon 4 | `#ff2d3f` |
| Néon 5 (droite) | `#ff1f4b` |
| Point extérieur | `#ff5a24` → `#ff2447` |
| Centre du point | `#1b2432` |

## Principes graphiques

- Trait principal de 28 px (sur une grille de 1024), extrémités et jonctions
  arrondies.
- Deux halos : flou de 28 px (large, opacité 0.3) et flou de 10 px (serré,
  opacité 0.45).
- Fond légèrement dégradé, liseré discret et halo central orangé.
- Lisibilité vérifiée à 1024, 128 et 32 px.

## Fichiers

- `assets/geotag-icon.svg` — source vectorielle officielle (1024×1024).
- `assets/geotag-icon.png` — rastérisation 1024×1024 (générée).
- `scripts/render-icon.mjs` — rendu officiel SVG → PNG.
- `scripts/render-preview.mjs` — outil de prévisualisation pour les futures
  propositions (largeur paramétrable).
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
- Vérifier la lisibilité à 32×32 px (bulle et relief reconnaissables).
- Conserver le contraste fond sombre / trait néon et les marges internes.
- Ne pas réintroduire la palette bleue initiale ni l'icône VisuGPS2 : elles ne
  font pas partie de l'identité validée.
