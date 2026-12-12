# Journal des versions — GeoTag

## Non publié — 2026-12-12

### Ajouté

- Sélection du dossier de sauvegarde via un sélecteur natif : les trois
  variantes peuvent être écrites dans une arborescence libre sous
  `etiquettes` (ou ailleurs).
- Mémorisation du dernier dossier utilisé (`localStorage`
  `geotag_last_save_dir`), proposé comme point de départ au clic suivant.
- Bouton **Dossier par défaut** affiché lorsque le dossier courant sort de
  l'arborescence `etiquettes` ; il rétablit la racine partagée.
- Commande Rust `pick_directory` et paramètre `dir` optionnel sur
  `list_etiquettes` / `write_etiquette` (`tauri-plugin-dialog` 2, appelé côté
  Rust).
- Watcher récursif : `etiquette-changed` porte désormais le chemin relatif à
  la racine (ex. `cols/2026/x.svg`).

### Modifié

- `write_etiquette` accepte un répertoire cible absolu ; le parent du fichier
  doit toujours être exactement ce répertoire.
- Le bouton principal ouvre le sélecteur avant toute vérification de conflit ;
  une annulation n'écrit rien.

### Tests

- `cargo test` : 9 tests (chemins relatifs d'événements, cible absolue/relative,
  écriture et lecture dans un sous-dossier).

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
