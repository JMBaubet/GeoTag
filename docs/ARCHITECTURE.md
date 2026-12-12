# Architecture système — GeoTag

## 1. Vue d'ensemble

GeoTag est une application **Tauri 2** dont le frontend est un unique fichier
`index.html` (HTML/CSS/JS, sans framework). Le processus Rust assure trois
rôles : résolution du répertoire partagé, lecture/écriture des SVG, et
surveillance du répertoire pour notifier l'interface.

```
┌──────────────────────────── WebView (index.html) ───────────────────────────┐
│  UI / moteur SVG / Mapbox GL JS / catalogue MDI                            │
│      │ invoke('list_etiquettes' | 'read_etiquette' | 'write_etiquette')     │
│      │ invoke('pick_directory' | 'etiquettes_dir')                          │
│      ▲ listen('etiquette-changed', { name, kind })                          │
└──────┼──────────────────────────────────────────────────────────────────────┘
       │ IPC Tauri
┌──────▼──────────────────── Processus Rust (src-tauri) ──────────────────────┐
│  commandes Tauri  ── fs ──►  .../com.jean-marc.baubet.visugps2/etiquettes/  │
│  watcher notify   ◄── événements ───────────────────────────────────────────┘
└──────────────────────────────────────────────────────────────────────────────┘
                                        ▲
                                        │ écriture
                          Programme Rust externe (producteur d'étiquettes)
```

Le répertoire est **partagé avec VisuGPS2** et n'est pas dérivé de
`app_data_dir()` : l'identifiant Tauri de GeoTag
(`com.jean-marc.baubet.geotag`) diffère du namespace de données historique
(`com.jean-marc.baubet.visugps2`).

## 2. Répertoire de données

Construit dans `src-tauri/src/lib.rs` à partir de `dirs::data_dir()` :

| OS | Chemin |
|---|---|
| macOS | `$HOME/Library/Application Support/com.jean-marc.baubet.visugps2/etiquettes` |
| Windows | `%APPDATA%\com.jean-marc.baubet.visugps2\etiquettes` |
| Linux | `$XDG_DATA_HOME/com.jean-marc.baubet.visugps2/etiquettes` (repli `~/.local/share/...`) |

Le répertoire est créé par `list_etiquettes`, `write_etiquette` et au démarrage
(`setup`). Un échec de création n'empêche pas l'application de démarrer.

## 3. Backend Rust (`src-tauri/src/lib.rs`)

### 3.1 Commandes exposées

| Commande | Signature | Comportement |
|---|---|---|
| `list_etiquettes` | `async fn(dir: Option<String>) -> Result<Vec<String>, String>` | Crée le répertoire cible, liste les fichiers `.svg`, tri alphabétique. `dir` absent → répertoire partagé. |
| `read_etiquette` | `async fn(name: String) -> Result<String, String>` | Valide le nom puis retourne le contenu texte (répertoire partagé). |
| `write_etiquette` | `async fn(name: String, content: String, dir: Option<String>) -> Result<(), String>` | Valide le nom, crée le parent, écrit le fichier dans le répertoire cible. |
| `pick_directory` | `async fn(default_path: Option<String>) -> Result<Option<String>, String>` | Ouvre le sélecteur de dossier natif ; `None` = annulation. Le point de départ est ignoré s'il n'existe plus. |
| `etiquettes_dir` | `fn() -> Result<String, String>` | Retourne le chemin absolu du répertoire partagé (diagnostic frontend). |

Le sélecteur natif vient de `tauri-plugin-dialog`, appelé **côté Rust**
uniquement : aucune permission de capacité ni API JS supplémentaire n'est
nécessaire. La commande est `async`, car `blocking_pick_folder` ne doit jamais
s'exécuter sur le thread principal.

### 3.2 Validation des noms et du répertoire cible

`validate_name` refuse :

- chaîne vide ou commençant par `.` ;
- `/`, `\`, `..`, `:` et `\0` ;
- toute extension autre que `.svg` (insensible à la casse).

`safe_path_in` ajoute une défense en profondeur : le parent du chemin construit
doit être exactement le répertoire cible. Ces règles couvrent le test de
path traversal de la spécification (`read_etiquette("../secret")`).

`resolve_target_dir` impose un chemin **absolu** lorsqu'un dossier est fourni ;
il n'est jamais construit à partir d'un nom de fichier. Le dossier peut être
n'importe où sur la machine, car il résulte d'un choix explicite de
l'utilisateur dans le sélecteur natif ; les noms de fichiers restent validés
comme ci-dessus.

### 3.3 Watcher

- `notify::recommended_watcher` (FSEvents / ReadDirectoryChangesW / inotify).
- Thread dédié nommé `etiquettes-watcher`, `RecursiveMode::Recursive` pour
  suivre toute l'arborescence sous `etiquettes`.
- Canal `std::sync::mpsc` + `recv_timeout(400 ms)` pour permettre l'arrêt.
- Seuls `EventKind::Create` et `EventKind::Modify` sur des fichiers `.svg`
  produisent un événement.
- Payload émis vers le frontend, avec un chemin **relatif à la racine** :

```json
{ "name": "cols/2026/col__red__500__center.svg", "kind": "created" }
```

`kind` vaut `created` ou `modified`. Les fichiers non `.svg`, les chemins hors
de la racine et les composants cachés (`.` initial) sont ignorés. L'arrêt est
demandé par `RunEvent::Exit` via un `Arc<AtomicBool>` géré dans l'état Tauri
(`WatcherControl`).
- Un échec de watcher est journalisé sur stderr ; l'application continue.

### 3.4 Tests unitaires

`cargo test` couvre : noms acceptés/refusés, suffixe du chemin, chemins
d'événement relatifs acceptés/refusés, filtrage `created`/`modified`, filtrage
des chemins `.svg` sous la racine, répertoires cibles absolus/relatifs, et un
aller-retour écriture → liste → lecture dans un répertoire temporaire, y
compris dans des sous-dossiers (les commandes délèguent aux helpers
`*_in_dir`, testables sans toucher aux données réelles).

## 4. Frontend (`index.html`)

### 4.1 Organisation

Le fichier conserve son découpage historique en sections numérotées :

| Section | Rôle |
|---|---|
| 0 | Détection `IS_TAURI` |
| 1–10 | Palette, icônes locales, presets, géométrie SVG |
| 11–18 | Fond automatique, fallback procédural, drag, zoom |
| 19 | Mapbox (carte, terrain 3D, marqueur) |
| 20 | `readOptions` / `render` |
| 21–22 | Initialisation UI et écouteurs |
| 23–26 | MDI : catalogue, modale, mots-clés |
| 27 | **Intégration Tauri** : sauvegarde, écouteur d'événements, token |

Le moteur SVG (`buildVariantData`, `bodyFor`, `standaloneSVG`, `combinedSVG`)
et la logique Mapbox ne sont pas modifiés : les ajouts se limitent à
l'initialisation Tauri et aux points d'entrée/sortie fichiers.

### 4.2 Points d'intégration

- `IS_TAURI` : `typeof window.__TAURI__ !== 'undefined' && !!window.__TAURI__.core`.
- `renderSidePreviews()` : génère les six aperçus de la colonne droite
  (ordre **droite, centre, gauche**, damier puis blanc) en SVG inline. Le rendu
  inline évite le fond blanc que certains WebView appliquent aux filtres SVG
  dans une `<img>` ; les IDs de `defs` sont suffixés par moitié et variante pour
  éviter les collisions. Elle est appelée à la fin de `render()`. Chaque aperçu
  est enveloppé dans `.sp-scaler` ; `applySidePreviewsZoom()` redimensionne les
  attributs `width`/`height` du SVG (et non un `transform` CSS) pour conserver
  un rendu vectoriel net, avec clip par cellule.
- `saveCurrentEtiquettes()` : ouvre `pick_directory` (annulation = arrêt sans
  écriture), mémorise le dossier choisi, vérifie via `list_etiquettes` les
  fichiers existants, demande confirmation en cas de conflit, puis écrit
  `center`, `left`, `right` avec un en-tête XML dans le dossier choisi.
- `updateSaveTargetUI()` : affiche le dossier cible courant et le bouton
  **Dossier par défaut** uniquement quand ce dossier sort de l'arborescence
  `etiquettes` (comparaison insensible à la casse, frontière de séparateur).
- `persistSaveTarget()` / `restoreSaveTarget()` : mémorisation du dernier
  dossier dans `localStorage` (clé `geotag_last_save_dir`).
- `askOverwrite()` / `initConfirmModal()` : modale « Fichiers déjà présents »
  avec les boutons Annuler / Écraser.
- `scheduleEtiquettesRefresh(name)` : debounce 150 ms des événements watcher.
- `protectMapboxToken()` : bloque `copy`, `cut`, `contextmenu`, `dragstart`.
- `setTokenWidgetVisible(visible)` : masque le widget token quand Mapbox est
  chargé, le réaffiche sur erreur d'authentification.
- `initTauri()` : adapte le libellé du bouton, lit `etiquettes_dir`, restaure le
  dernier dossier de sauvegarde mémorisé et met à jour le bloc « Dossier de
  sauvegarde », installe `listen('etiquette-changed')` et charge la liste si
  elle est présente.

> La section « Étiquettes enregistrées » et le panneau de code ayant été
> retirés de l'interface simplifiée, `refreshEtiquettesList` et
> `loadEtiquettePreview` restent définies mais n'ont plus de point d'entrée
> visible.

### 4.3 Disposition 80/20

Le sélecteur Satellite / Damier / Clair / Carte a été supprimé. Le `<main>`
contient désormais :

```
.toolbar
.map-controls
.stage-body  (grid 4fr / 1fr)
├── .canvas  (carte Mapbox ou fallback procédural)
└── .side-previews
    ├── .sp-half.sp-checker  (3 variantes sur damier)
    └── .sp-half.sp-white    (3 variantes sur fond blanc)
```

La colonne gauche affiche toujours la carte : Mapbox si un token est appliqué,
sinon le fond procédural ou l'image de fond détectée. `setBg('map')` est appelé
au démarrage.

La toolbar de visualisation (`.map-controls`) regroupe le token, le zoom, le
sélecteur de variante Centre / Gauche / Droite, 3D/2D et Recentrer. Le widget
d'altitude a été retiré. Quand Mapbox est chargé, le widget token est masqué ;
il réapparaît si le token est refusé. Le curseur de zoom agit sur la bulle de la
carte et sur les six aperçus damier/blanc.

### 4.4 Modale MDI

- Tuiles de 160 px minimum, glyphes de 39 px (~150 % de la taille historique).
- Un clic sélectionne l'icône en attente (`mdiPendingName`) sans l'appliquer.
- Le bouton vert **✓ Valider** apparaît dans l'en-tête dès qu'une icône est
  sélectionnée ; il charge l'icône (`selectMdiIcon`) puis ferme la modale.
- Un double-clic vaut validation directe.

### 4.5 Mode navigateur

Sans `window.__TAURI__` :

- `initTauri()` ne fait rien ;
- la section « Étiquettes enregistrées » n'est plus présente ;
- le bouton principal conserve le téléchargement Blob historique ;
- aucun appel `invoke` n'est effectué.

## 5. Flux

### 5.1 Démarrage

1. `initUI`, références MDI, événements, drag, zoom.
2. `render()` : SVG principal + six aperçus.
3. `setBg('map')` : la carte occupe la colonne gauche.
4. Si Tauri : `initTauri()` (libellé, écouteur, chemin).
5. Si token en `localStorage` : `applyMapboxToken()` après 100 ms.
   Sinon : `applyAutoImage()` (image de fond éventuelle, sinon procédural).

### 5.2 Sauvegarde depuis l'interface

Les noms suivent le schéma
`<libellé>__<couleur>__<intensité>__<orientation>.svg`
(ex. `km-10__light-green__500__left.svg`). Le double underscore sépare les
champs ; les tirets restent autorisés dans le libellé et la couleur. Le
programme Rust externe doit utiliser le même schéma.

```
Clic « Enregistrer les 3 variantes »
  → pick_directory(default_path = dernier dossier, sinon racine etiquettes)
      → annulation : toast « Enregistrement annulé », rien n'est écrit
      → dossier choisi mémorisé (localStorage `geotag_last_save_dir`)
  → list_etiquettes({ dir }) (détection des conflits dans ce dossier)
      → si conflit : modale « Fichiers déjà présents » (Annuler / Écraser)
  → write_etiquette({ name, content, dir }) ×3 (center, left, right)
  → toast de confirmation avec le chemin relatif (ex. etiquettes/cols/2026)
```

Le dossier peut être n'importe quel répertoire choisi dans le sélecteur natif ;
s'il sort de l'arborescence `etiquettes`, le bouton **Dossier par défaut**
permet de revenir à la racine partagée (et efface la mémorisation). Si
l'utilisateur annule la confirmation d'écrasement, aucun fichier n'est écrit.

Le watcher voit ces écritures (récursif) et émet des événements avec le chemin
relatif ; le frontend les regroupe grâce au debounce de 150 ms.

### 5.3 Arrivée externe

Un programme Rust externe écrit `nouveau.svg` dans le répertoire :
`notify` → `etiquette-changed` → `scheduleEtiquettesRefresh`. L'écouteur reste
installé ; l'interface simplifiée n'affiche plus de liste, l'événement n'a donc
plus d'effet visible.

## 6. Configuration

| Fichier | Rôle |
|---|---|
| `src-tauri/tauri.conf.json` | Produit, fenêtre 1200×800, bundle, `withGlobalTauri` |
| `src-tauri/capabilities/default.json` | `core:default`, `core:event:default` |
| `src-tauri/Cargo.toml` | tauri 2, tauri-plugin-dialog 2, notify 6, dirs 5, serde |
| `vite.config.js` | port 1421 strict, ignore `src-tauri` |
| `package.json` | Vite 6, CLI Tauri, `@resvg/resvg-js` (dev uniquement) |

`app.withGlobalTauri: true` est **indispensable** : la spécification utilise
`window.__TAURI__.core.invoke` et `window.__TAURI__.event.listen`, qui ne sont
exposés que par l'API globale.

## 7. Sécurité

- Toutes les opérations fichiers passent par Rust ; le plugin `tauri-plugin-fs`
  n'est pas installé.
- Validation stricte des noms + vérification du parent (path traversal).
- Le répertoire cible d'écriture est soit le répertoire partagé, soit un
  dossier **absolu choisi explicitement** par l'utilisateur dans le sélecteur
  natif ; aucun chemin relatif n'est accepté.
- `tauri-plugin-dialog` n'est appelé que depuis Rust : il n'ajoute aucune
  permission IPC ni surface d'attaque côté WebView.
- Le token Mapbox est masqué (`type="password"`), non sélectionnable et la
  copie/coupe/menu contextuel est bloquée côté interface.
- `csp: null` est nécessaire au chargement de Mapbox GL JS et du catalogue MDI
  depuis des CDN, mais implique de ne charger que des sources de confiance.

## 8. Écarts assumés par rapport à la spécification

| Point | Décision | Raison |
|---|---|---|
| `withGlobalTauri` | Ajouté explicitement | Sans lui, `window.__TAURI__` est absent. |
| `tauri-plugin-fs` | Omis | Toutes les E/S passent par les commandes Rust (§6). |
| onglets d'arrière-plan | Supprimés | §12.3 : la carte occupe 80 % en permanence. |
| bouton d'enregistrement | 3 fichiers SVG | §12.2 : centre, droite, gauche. |
| modale MDI | Sélection + **Valider** | §12.4 ; le clic n'applique plus immédiatement. |
| identité visuelle | Nouvelle icône GeoTag néon orange/rouge | Exigence utilisateur ; palette de la référence VisuGPS, source vectorielle commitée. |
| toolchain Rust | ≥ 1.92 | Exigence de Tauri 2.13 (version résolue). |

## 9. Limites connues

- Le token Mapbox reste stocké en clair dans `localStorage` (comportement
  historique) ; le masquage est une protection d'affichage, pas un coffre-fort.
- Mapbox GL JS et le catalogue MDI dépendent du réseau (CDN). Sans réseau, la
  carte 3D et le catalogue distant ne fonctionnent pas ; le fond procédural et
  les icônes locales restent disponibles.
- Les événements `notify` peuvent être multiples pour une même écriture ;
  le debounce frontend les agrège.
- Aucun mécanisme de suppression/renommage n'est exposé ; l'interface
  simplifiée n'affiche plus de liste ni d'aperçu de fichier enregistré.
- Le sélecteur de dossier est natif : il n'existe qu'en mode Tauri. En
  navigateur, le téléchargement Blob reste inchangé et le dossier n'est pas
  choisi.
- La vérification « sous `etiquettes` » compare les chaînes de caractères :
  les liens symboliques et les chemins non normalisés par le sélecteur ne sont
  pas résolus.
- Une fois Mapbox chargé, le widget token est masqué ; pour changer de token,
  il faut vider `localStorage` ou relancer l'application.
