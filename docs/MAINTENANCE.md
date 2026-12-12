# Maintenance — GeoTag

## 1. Environnement

```bash
node --version    # ≥ 20
rustc --version   # ≥ 1.92 (Tauri 2.13)
rustup update stable
npm install
```

## 2. Commandes

| Commande | Usage |
|---|---|
| `npm run dev` | Interface seule dans un navigateur (mode dégradé volontaire). |
| `npm run tauri dev` | Application desktop complète (Rust + WebView). |
| `npm run build` | Build frontend dans `dist/`. |
| `cargo test --manifest-path src-tauri/Cargo.toml` | Tests unitaires Rust. |
| `cargo check --manifest-path src-tauri/Cargo.toml` | Vérification de compilation rapide. |
| `npm run tauri build` | Bundle de production. |
| `npm run icon` | Régénère toutes les icônes depuis le SVG source. |

Le serveur de développement écoute sur **1421** ; le port 1420 est laissé à
VisuGPS2. `vite.config.js` et `tauri.conf.json` (`build.devUrl`) doivent rester
alignés sur le même port.

## 3. Recettes

### Ajouter une commande Tauri

1. Implémenter la fonction dans `src-tauri/src/lib.rs` avec
   `#[tauri::command]` et `Result<_, String>`.
2. L'ajouter à `tauri::generate_handler![…]` dans `run()`.
3. L'appeler côté frontend via `tauriInvoke('ma_commande', { … })` dans la
   section 27 de `index.html`.
4. Si la commande manipule un nom de fichier, réutiliser `validate_name` /
   `safe_path`.
5. Mettre à jour ce document et `docs/ARCHITECTURE.md` (tableau des commandes).

### Modifier le nommage des fichiers enregistrés

`saveCurrentEtiquettes()` construit
`${o.fullSlug}${FIELD_SEP}${variant}.svg`, avec `FIELD_SEP = '__'`. Le schéma
est `<libellé>__<couleur>__<intensité>__<orientation>.svg`
(ex. `km-10__light-green__500__left.svg`). Pour changer le schéma, modifier
`FIELD_SEP` et cette fonction ; les commandes Rust acceptent tout nom `.svg`
valide. Vérifier ensuite les fichiers écrits et le watcher.

Le slug de base (`#in-slug`) est recalculé à chaque modification du texte ; le
slug complet et le nom de fichier suivent. Une saisie manuelle du slug est
écrasée à la prochaine modification du texte.

### Modifier le répertoire de sauvegarde

La racine partagée est calculée par `etiquettes_path()` dans `lib.rs`. Le
dernier dossier choisi est mémorisé côté frontend dans `localStorage`
(clé `geotag_last_save_dir`) : `saveCurrentEtiquettes()` ouvre `pick_directory`
avec ce dossier comme point de départ, puis transmet `dir` à `list_etiquettes`
et `write_etiquette`. Le bouton « Dossier par défaut » remet `saveTargetDir` à
`null` et supprime la clé. Pour repartir de zéro, vider cette clé
(`localStorage.removeItem('geotag_last_save_dir')`) ou modifier
`etiquettes_path()`. Le watcher doit rester `RecursiveMode::Recursive` pour
couvrir les sous-dossiers.

### Ajouter un champ dans la barre latérale

Ajouter le champ dans un `<fieldset>`, l'inclure dans `readOptions()` si sa
valeur influe sur le SVG, et appeler `render()` sur l'événement adéquat. Ne pas
toucher aux fonctions `bodyFor` / `standaloneSVG` sauf nécessité fonctionnelle.

### Changer l'icône de l'application

Voir `docs/BRANDING.md` : modifier le SVG source puis `npm run icon`.

## 4. Débogage

| Symptôme | Piste |
|---|---|
| Les modifications externes ne sont pas prises en compte | Vérifier les logs stderr `[etiquettes] surveillance active : …` au lancement. |
| `etiquettes_dir` échoue | Vérifier les droits sur `~/Library/Application Support/...`. |
| Token refusé | Il doit commencer par `pk.` ; la modale d'erreur Mapbox le signale. |
| Carte absente | Vérifier le réseau (CDN Mapbox) et la console WebView. |
| Icônes MDI absentes | Le catalogue dépend de jsdelivr/GitHub ; un fallback local existe. |
| `requires rustc 1.92` | `rustup update stable`. |
| Sélecteur de dossier absent | Vérifier que `tauri_plugin_dialog::init()` est enregistré dans `run()` et que le plugin compile (`cargo check`). |
| Page blanche | Ouvrir la console : une erreur avant les blocs `GO` interrompt le script. |

Le chemin retourné par `etiquettes_dir` reste disponible pour le diagnostic
(console ou appel direct).

## 5. Checklist de validation

### Spécification initiale

1. `npm run tauri dev` ouvre la fenêtre GeoTag avec l'interface.
2. `await window.__TAURI__.core.invoke('etiquettes_dir')` retourne le chemin
   `…/visugps2/etiquettes`.
3. Créer manuellement `test.svg` dans ce répertoire : le watcher émet un
   événement (vérifier les logs Rust) ; l'interface simplifiée n'affiche plus
   de liste.
4. Cliquer sur le bouton d'enregistrement : les trois fichiers apparaissent
   dans le répertoire.
5. `read_etiquette("../secret")` retourne une erreur (test Rust + test manuel).
6. Ouvrir `index.html` via `npm run dev` : téléchargement Blob, aucune erreur
   `invoke`.

### Évolutions demandées

7. Le token Mapbox est affiché masqué ; copier/couper est bloqué.
8. L'enregistrement desktop écrit **centre, gauche et droite**.
9. La colonne gauche (carte) occupe ~80 %, la droite ~20 % avec deux moitiés
   (damier en haut, blanc en bas) et trois étiquettes chacune.
10. La modale MDI affiche des icônes ~150 % plus grandes.
11. Sélectionner une icône fait apparaître **✓ Valider** en haut à droite ;
    la validation applique l'icône et ferme la modale.
12. Un fichier modifié par le programme externe déclenche `etiquette-changed`
    côté Rust (l'interface simplifiée ne l'affiche plus).
13. Enregistrer alors qu'un fichier existe déjà : la modale de confirmation
    apparaît ; « Annuler » n'écrit rien, « Écraser » remplace les trois fichiers.
14. Une fois Mapbox chargé, le widget token disparaît ; il réapparaît si le
    token est refusé.
15. Le curseur de zoom s'applique à la bulle de la carte et aux six aperçus
    damier/blanc (redimensionnement SVG net), avec retour à 100 % via le bouton
    de réinitialisation.
16. Le nom enregistré respecte
    `<libellé>__<couleur>__<intensité>__<orientation>.svg`
    (ex. `km-10__light-green__500__left.svg`).
17. « Enregistrer les 3 variantes » ouvre le sélecteur de dossier natif ;
    « Annuler » n'écrit aucun fichier.
18. Choisir un sous-dossier de `etiquettes` : les trois SVG y sont écrits ; au
    clic suivant, le sélecteur s'ouvre sur ce même dossier, y compris après
    redémarrage.
19. Choisir un dossier hors de `etiquettes` : le bouton « Dossier par défaut »
    apparaît ; un clic le masque et rétablit la racine partagée pour la
    prochaine sauvegarde.
20. Un fichier créé ou modifié dans un sous-dossier déclenche
    `etiquette-changed` avec un chemin relatif (`sub/fichier.svg`).

## 6. Git

- Branche principale : `main`.
- Convention de messages : `feat:`, `fix:`, `docs:`, `chore:`, `refactor:`.
- Un commit par évolution cohérente (scaffold, backend, frontend, docs,
  corrections).
- Aucun remote n'est configuré par défaut ; `git push` reste une action
  explicite.

## 7. Règle de documentation

Toute modification d'une commande, d'un flux, d'un chemin ou d'une contrainte
doit mettre à jour `docs/ARCHITECTURE.md` et `docs/CHANGELOG.md` dans le même
commit. La documentation est la référence de maintenance du projet.
