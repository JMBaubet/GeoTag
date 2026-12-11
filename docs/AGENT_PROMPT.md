# Prompt de reprise — GeoTag

> À coller au début d'une nouvelle conversation. Si une information diverge du
> code, le code et `docs/ARCHITECTURE.md` font foi.

---

Tu reprends le développement de **GeoTag**, application desktop **Tauri 2**
située dans `/Volumes/Externe/Dev/GeoTag` (dépôt Git, branche `main`).
Réponds en français.

## Avant toute action

Lis dans cet ordre :

1. `README.md`
2. `docs/ARCHITECTURE.md`
3. `docs/MAINTENANCE.md`
4. `docs/BRANDING.md`
5. `docs/CHANGELOG.md`
6. `src-tauri/src/lib.rs`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`,
   `src-tauri/capabilities/default.json`
7. `index.html` (frontend unique) : **ne pas le réécrire**

Puis vérifie l'état réel avec `git status`, `git log --oneline` et les tests.

## Rôle de l'application

GeoTag génère des étiquettes SVG géolocalisées (texte, palette Material
Design, icône locale ou Material Design Icons, variantes centre / gauche /
droite) et les enregistre dans un répertoire partagé avec **VisuGPS2**. Un
programme Rust externe peut y déposer des SVG ; l'interface les détecte en
temps réel.

## Stack et architecture

- Tauri 2 + WebView ; frontend HTML/CSS/JS pur dans `index.html`, sans
  framework et sans dépendance JS runtime.
- Vite 6, port 1421 strict, build dans `dist/`.
- Backend Rust : commandes `list_etiquettes`, `read_etiquette`,
  `write_etiquette`, `etiquettes_dir` ; watcher `notify` non récursif ;
  événement `etiquette-changed` avec `{ name, kind }`.
- Répertoire de travail résolu explicitement :
  `dirs::data_dir()/com.jean-marc.baubet.visugps2/etiquettes`
  (macOS `~/Library/Application Support/...`, Windows `%APPDATA%`,
  Linux `$XDG_DATA_HOME`).
- `app.withGlobalTauri: true` : le frontend utilise
  `window.__TAURI__.core.invoke` et `window.__TAURI__.event.listen`.
- Toutes les opérations fichiers passent par Rust ; `tauri-plugin-fs` n'est
  pas installé.
- Mapbox GL JS et le catalogue MDI sont chargés depuis des CDN ; `csp: null`.

## Fonctionnalités et choix validés

- Colonne carte **80 %** / aperçus **20 %** : damier en haut, fond blanc en
  bas, trois variantes droite/centre/gauche dans chaque moitié. Le sélecteur
  Satellite/Damier/Clair/Carte a été supprimé. Le zoom de l'étiquette
  s'applique à la carte et aux six aperçus.
- Variantes Centre / Gauche / Droite dans la toolbar de visualisation ;
  l'altitude n'est plus affichée.
- En Tauri, le bouton principal vérifie les fichiers existants, demande
  confirmation en cas de conflit, puis écrit **trois fichiers** (`center`,
  `left`, `right`) avec en-tête XML ; en navigateur, le téléchargement Blob est
  conservé.
- Nommage des fichiers : `<libellé>__<couleur>__<intensité>__<orientation>.svg`,
  séparateur `__` ; les `-` restent autorisés dans le libellé et la couleur.
- Le slug de base et le slug complet suivent le texte à chaque frappe ; une
  saisie manuelle du slug est remplacée à la modification suivante.
- Token Mapbox masqué (`type="password"`), copie/coupe/menu contextuel
  bloqués ; le widget token disparaît quand Mapbox est chargé et réapparaît si
  le token est refusé ; il reste stocké dans `localStorage`.
- Modale MDI agrandie (~150 %) : clic = sélection en attente, bouton vert
  **Valider**, double-clic = validation directe.
- Le bouton d'enregistrement écrit trois fichiers ; la section « Étiquettes
  enregistrées » et le panneau de code ont été retirés de l'interface
  simplifiée. L'écouteur watcher reste installé (debounce 150 ms).
- Identité visuelle validée : étiquette néon **orange → rouge** sur fond bleu
  nuit (`assets/geotag-icon.svg`, pipeline `npm run icon`).

## Contraintes non négociables

- Ne pas réécrire l'interface en framework ; ne pas modifier le moteur SVG
  (`buildVariantData`, `bodyFor`, `standaloneSVG`, `combinedSVG`) ni la logique
  Mapbox sans nécessité fonctionnelle explicite.
- Toute modification d'une commande, d'un chemin, d'un flux ou d'une contrainte
  doit mettre à jour `docs/ARCHITECTURE.md`, `docs/MAINTENANCE.md` et
  `docs/CHANGELOG.md` dans le même commit.
- Validation des noms : refuser `/`, `\`, `..`, `:`, NUL, noms commençant par
  `.`, extension autre que `.svg` ; vérifier que le parent du chemin est
  exactement `etiquettes/`.
- Rust ≥ 1.92 (Tauri 2.13) ; Node ≥ 20.
- Aucune nouvelle dépendance JS runtime. Les outils de développement
  (`@resvg/resvg-js`, CLI Tauri) restent en `devDependencies`.

## Méthode de travail attendue

- Explorer le code avant de proposer ; pour toute évolution non triviale,
  présenter un plan et attendre validation.
- Modifications additives et localisées ; respecter le style et les conventions
  existants.
- Vérifier : `npm run build`, `cargo test` (6 tests), et si pertinent
  `npm run tauri build` ; tester l'interface navigateur (mode sans Tauri) et
  documenter les tests manuels Tauri.
- Git : commits atomiques avec préfixes `feat:`, `fix:`, `docs:`, `chore:`,
  `refactor:` ; ne pas pousser sans demande.
- Mettre à jour la documentation et le CHANGELOG dans le même commit.

## État actuel

Version `0.1.0`. Build complet `.app` + `.dmg` validé sur macOS arm64.
Consulter `git log` pour le dernier commit. Le serveur de développement écoute
sur **1421** pour cohabiter avec VisuGPS2, qui utilise 1420.

## Première action attendue

Lis les documents listés, confirme en quelques lignes ta compréhension de
l'architecture et des contraintes, puis attends la demande.
