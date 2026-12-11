# Journal des versions — GeoTag

## 0.1.0 — 2026-12-11

### Ajouté

- Projet Tauri 2 complet autour du frontend `index.html` existant.
- Identité visuelle GeoTag validée : étiquette néon orange → rouge sur fond
  bleu nuit (`assets/geotag-icon.svg`), pipeline `npm run icon` (SVG → PNG →
  jeu d'icônes Tauri).
- Backend Rust :
  - commandes `list_etiquettes`, `read_etiquette`, `write_etiquette`,
    `etiquettes_dir` ;
  - résolution explicite du répertoire partagé
    `com.jean-marc.baubet.visugps2/etiquettes` ;
  - validation des noms (path traversal, extension `.svg`) ;
  - watcher `notify` non récursif émettant `etiquette-changed` ;
  - tests unitaires de validation et de filtrage d'événements.
- Frontend :
  - sauvegarde des variantes centre, gauche et droite ;
  - écoute des modifications externes avec debounce ;
  - disposition carte 80 % / aperçus 20 % (damier et fond blanc) ;
  - modale MDI agrandie avec sélection en attente et bouton **Valider** ;
  - token Mapbox masqué et non copiable.

### Modifié

- Le sélecteur Satellite / Damier / Clair / Carte est supprimé : la colonne
  gauche affiche toujours la carte (Mapbox ou fallback procédural).
- Le bouton principal devient « Enregistrer les 3 variantes » en mode desktop ;
  en navigateur, le téléchargement Blob est conservé.
- `app.withGlobalTauri` activé pour exposer `window.__TAURI__`.
- Port de développement déplacé de `1420` à `1421` (Vite et `devUrl` Tauri)
  pour cohabiter avec VisuGPS2.
- Variantes Centre / Gauche / Droite déplacées dans la toolbar de
  visualisation ; widget d'altitude supprimé.
- Widget token Mapbox masqué lorsque la carte est chargée, réaffiché si le
  token est refusé.
- Confirmation d'écrasement avant l'enregistrement si un fichier existe déjà.
- Noms de fichiers SVG : champs séparés par `__`
  (`<libellé>__<couleur>__<intensité>__<orientation>.svg`), les tirets restant
  autorisés dans le libellé et la couleur.
- Le curseur de zoom s'applique aussi aux six aperçus damier/blanc, avec un
  redimensionnement SVG net (pas de `transform` CSS pixelisé).
- Le slug de base et le slug complet suivent automatiquement le texte ; une
  saisie manuelle du slug est remplacée à la prochaine modification du texte.

### Supprimé

- Panneau « Code SVG généré » et bouton « Copier le code SVG ».
- Sélecteur de fichier de fond (« Choose File ») ; le champ URL de fond reste
  disponible.
- Section « Étiquettes enregistrées » et variante « Toutes », retirées lors de
  la simplification de l'interface.

### Sécurité

- Rejet des noms contenant `/`, `\`, `..`, `:`, `\0`, commençant par `.` ou
  sans extension `.svg`.
- Vérification que le parent du chemin résolu est exactement `etiquettes/`.
- Blocage de la copie/coupe et du menu contextuel sur le champ token.

### Documentation

- `README.md`, `docs/ARCHITECTURE.md`, `docs/BRANDING.md`,
  `docs/MAINTENANCE.md` et ce journal.
