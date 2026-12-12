//! Backend GeoTag.
//!
//! Ce crate expose au frontend (index.html) quatre commandes de gestion des
//! fichiers SVG et un watcher de répertoire. Le répertoire de travail est
//! partagé avec VisuGPS2 : `.../com.jean-marc.baubet.visugps2/etiquettes`.
//! Il est résolu explicitement car l'identifiant Tauri de GeoTag est différent
//! (`com.jean-marc.baubet.geotag`) : `app_data_dir()` pointerait ailleurs.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::RecvTimeoutError;
use std::sync::Arc;
use std::time::Duration;

use notify::{Event, EventKind, RecursiveMode, Watcher};
use serde::Serialize;
use tauri::{Emitter, Manager};
use tauri_plugin_dialog::DialogExt;

/// Namespace applicatif VisuGPS2, volontairement indépendant de l'identifiant
/// Tauri de GeoTag : c'est le contrat de partage de fichiers avec le programme
/// Rust externe qui produit les étiquettes.
const DATA_NAMESPACE: &str = "com.jean-marc.baubet.visugps2";
const ETIQUETTES_FOLDER: &str = "etiquettes";

/// État partagé permettant de demander l'arrêt du thread de surveillance.
struct WatcherControl {
    stop: Arc<AtomicBool>,
}

/// Payload émis vers le frontend sur `etiquette-changed`.
#[derive(Clone, Serialize)]
struct EtiquetteChanged {
    name: String,
    kind: String,
}

/// Répertoire de données de l'utilisateur + namespace VisuGPS2 + `etiquettes`.
///
/// - macOS : `$HOME/Library/Application Support/...`
/// - Windows : `%APPDATA%\...`
/// - Linux : `$XDG_DATA_HOME/...` (repli `~/.local/share/...`)
fn etiquettes_path() -> Result<PathBuf, String> {
    let base = dirs::data_dir()
        .ok_or_else(|| "Répertoire de données utilisateur introuvable".to_string())?;
    Ok(base.join(DATA_NAMESPACE).join(ETIQUETTES_FOLDER))
}

/// Résout le répertoire cible d'une opération : le répertoire partagé quand
/// aucun dossier n'est fourni, sinon le dossier choisi par l'utilisateur. Un
/// chemin relatif est refusé pour éviter toute ambiguïté par rapport au cwd.
fn resolve_target_dir(dir: Option<String>) -> Result<PathBuf, String> {
    let Some(dir) = dir
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
    else {
        return etiquettes_path();
    };

    let path = PathBuf::from(&dir);
    if !path.is_absolute() {
        return Err(format!("Répertoire de sauvegarde invalide : « {dir} »"));
    }
    Ok(path)
}

/// Refuse tout nom qui ne peut pas désigner un fichier SVG ordinaire du
/// répertoire `etiquettes` (protection contre le path traversal).
fn validate_name(name: &str) -> Result<(), String> {
    let invalid = name.is_empty()
        || name.starts_with('.')
        || name.contains('/')
        || name.contains('\\')
        || name.contains("..")
        || name.contains(':')
        || name.contains('\0')
        || !name.to_ascii_lowercase().ends_with(".svg");

    if invalid {
        Err(format!("Nom de fichier invalide : « {name} »"))
    } else {
        Ok(())
    }
}

/// Construit le chemin absolu d'une étiquette dans un répertoire donné.
fn safe_path_in(dir: &Path, name: &str) -> Result<PathBuf, String> {
    validate_name(name)?;
    let path = dir.join(name);

    // Défense en profondeur : le parent doit être exactement le répertoire ciblé.
    if path.parent() != Some(dir) {
        return Err(format!("Chemin hors du répertoire etiquettes : « {name} »"));
    }
    Ok(path)
}

/// Implémentation testable de `list_etiquettes`.
fn list_in_dir(dir: &Path) -> Result<Vec<String>, String> {
    fs::create_dir_all(dir)
        .map_err(|e| format!("Création impossible de {} : {e}", dir.display()))?;

    let entries =
        fs::read_dir(dir).map_err(|e| format!("Lecture impossible de {} : {e}", dir.display()))?;

    let mut names = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| format!("Entrée de répertoire illisible : {e}"))?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            // Même règle que les commandes : un fichier listé doit être lisible.
            if validate_name(name).is_ok() {
                names.push(name.to_string());
            }
        }
    }
    names.sort();
    Ok(names)
}

/// Implémentation testable de `read_etiquette`.
fn read_in_dir(dir: &Path, name: &str) -> Result<String, String> {
    let path = safe_path_in(dir, name)?;
    fs::read_to_string(&path).map_err(|e| format!("Lecture impossible de « {name} » : {e}"))
}

/// Implémentation testable de `write_etiquette`.
fn write_in_dir(dir: &Path, name: &str, content: &str) -> Result<(), String> {
    let path = safe_path_in(dir, name)?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Création impossible de {} : {e}", parent.display()))?;
    }
    fs::write(&path, content).map_err(|e| format!("Écriture impossible de « {name} » : {e}"))
}

/// Liste triée des fichiers `.svg` du répertoire cible, créé au besoin.
///
/// `dir` absent → répertoire partagé `etiquettes` ; sinon dossier choisi par
/// l'utilisateur via `pick_directory`.
#[tauri::command]
async fn list_etiquettes(dir: Option<String>) -> Result<Vec<String>, String> {
    list_in_dir(&resolve_target_dir(dir)?)
}

/// Contenu texte d'une étiquette existante.
#[tauri::command]
async fn read_etiquette(name: String) -> Result<String, String> {
    read_in_dir(&etiquettes_path()?, &name)
}

/// Écrit (ou remplace) une étiquette dans le répertoire cible.
#[tauri::command]
async fn write_etiquette(
    name: String,
    content: String,
    dir: Option<String>,
) -> Result<(), String> {
    write_in_dir(&resolve_target_dir(dir)?, &name, &content)
}

/// Ouvre le sélecteur de dossier natif et retourne le dossier choisi.
///
/// `default_path` sert de point de départ (dernier dossier utilisé) ; il est
/// ignoré s'il n'existe plus. Un chemin `None` signifie que l'utilisateur a
/// annulé. La commande est asynchrone : `blocking_pick_folder` ne doit jamais
/// s'exécuter sur le thread principal.
#[tauri::command]
async fn pick_directory(
    app: tauri::AppHandle,
    default_path: Option<String>,
) -> Result<Option<String>, String> {
    let mut dialog = app
        .dialog()
        .file()
        .set_title("Dossier de sauvegarde des étiquettes");

    if let Some(candidate) = default_path
        .map(|path| path.trim().to_string())
        .filter(|path| !path.is_empty())
    {
        let candidate = PathBuf::from(candidate);
        if candidate.is_dir() {
            dialog = dialog.set_directory(candidate);
        }
    }

    match dialog.blocking_pick_folder() {
        Some(folder) => folder
            .into_path()
            .map(|path| Some(path.to_string_lossy().into_owned()))
            .map_err(|err| format!("Dossier choisi illisible : {err}")),
        None => Ok(None),
    }
}

/// Chemin absolu du répertoire, exposé pour l'affichage et le diagnostic.
#[tauri::command]
fn etiquettes_dir() -> Result<String, String> {
    Ok(etiquettes_path()?.to_string_lossy().into_owned())
}

/// Démarre un thread qui surveille `dir` et émet `etiquette-changed` pour
/// chaque création/modification de `.svg`.
///
/// Un échec (droits, inotify indisponible…) est journalisé mais ne bloque pas
/// le démarrage de l'application.
fn spawn_watcher(dir: PathBuf, app: tauri::AppHandle, stop: Arc<AtomicBool>) {
    let thread = std::thread::Builder::new()
        .name("etiquettes-watcher".to_string())
        .spawn(move || {
            let (tx, rx) = std::sync::mpsc::channel();
            let mut watcher = match notify::recommended_watcher(move |result| {
                let _ = tx.send(result);
            }) {
                Ok(watcher) => watcher,
                Err(err) => {
                    eprintln!("[etiquettes] création du watcher impossible : {err}");
                    return;
                }
            };

            if let Err(err) = watcher.watch(&dir, RecursiveMode::Recursive) {
                eprintln!(
                    "[etiquettes] surveillance impossible de {} : {err}",
                    dir.display()
                );
                return;
            }

            eprintln!("[etiquettes] surveillance active : {}", dir.display());

            while !stop.load(Ordering::Relaxed) {
                match rx.recv_timeout(Duration::from_millis(400)) {
                    Ok(Ok(event)) => emit_changes(&app, &event, &dir),
                    Ok(Err(err)) => eprintln!("[etiquettes] erreur notify : {err}"),
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => break,
                }
            }
        });

    if let Err(err) = thread {
        eprintln!("[etiquettes] démarrage du thread de surveillance impossible : {err}");
    }
}

/// Émet un événement par fichier `.svg` concerné par une création/modification.
fn emit_changes(app: &tauri::AppHandle, event: &Event, root: &Path) {
    let Some(kind) = change_kind(event) else {
        return;
    };
    for name in svg_names(event, root) {
        let payload = EtiquetteChanged {
            name,
            kind: kind.to_string(),
        };
        if let Err(err) = app.emit("etiquette-changed", payload) {
            eprintln!("[etiquettes] émission de l'événement impossible : {err}");
        }
    }
}

/// Type d'événement retenu, ou `None` pour tout le reste (Remove, Access…).
fn change_kind(event: &Event) -> Option<&'static str> {
    match event.kind {
        EventKind::Create(_) => Some("created"),
        EventKind::Modify(_) => Some("modified"),
        _ => None,
    }
}

/// Chemins relatifs (`/` comme séparateur) des fichiers `.svg` valides portés
/// par un événement notify. Les chemins hors de `root` sont ignorés.
fn svg_names(event: &Event, root: &Path) -> Vec<String> {
    event
        .paths
        .iter()
        .filter_map(|path| {
            let relative = path.strip_prefix(root).ok()?;
            let name = relative
                .components()
                .map(|component| component.as_os_str().to_str())
                .collect::<Option<Vec<_>>>()?
                .join("/");
            validate_relative_svg(&name).then_some(name)
        })
        .collect()
}

/// Refuse un chemin relatif qui sortirait de la racine surveillée, traverserait
/// un composant caché ou ne désignerait pas un fichier `.svg`.
fn validate_relative_svg(name: &str) -> bool {
    if name.is_empty() || !name.to_ascii_lowercase().ends_with(".svg") {
        return false;
    }

    let mut depth = 0;
    for component in Path::new(name).components() {
        match component {
            std::path::Component::Normal(part) => {
                let part = part.to_string_lossy();
                if part.is_empty() || part.starts_with('.') || part.contains(':') {
                    return false;
                }
                depth += 1;
            }
            _ => return false,
        }
    }
    depth > 0
}

/// Point d'entrée appelé par `main.rs`.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let stop = Arc::new(AtomicBool::new(false));
    let stop_for_setup = Arc::clone(&stop);

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(WatcherControl {
            stop: Arc::clone(&stop),
        })
        .setup(move |app| {
            match etiquettes_path() {
                Ok(dir) => {
                    if let Err(err) = fs::create_dir_all(&dir) {
                        eprintln!(
                            "[etiquettes] création impossible de {} : {err}",
                            dir.display()
                        );
                    } else {
                        spawn_watcher(dir, app.handle().clone(), Arc::clone(&stop_for_setup));
                    }
                }
                Err(err) => eprintln!("[etiquettes] {err}"),
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_etiquettes,
            read_etiquette,
            write_etiquette,
            pick_directory,
            etiquettes_dir
        ])
        .build(tauri::generate_context!())
        .expect("échec de l'initialisation de l'application GeoTag");

    app.run(|app_handle, event| {
        if matches!(event, tauri::RunEvent::Exit) {
            if let Some(control) = app_handle.try_state::<WatcherControl>() {
                control.stop.store(true, Ordering::Relaxed);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use notify::event::{CreateKind, ModifyKind, RemoveKind};

    fn event(kind: EventKind, paths: &[&str]) -> Event {
        Event {
            kind,
            paths: paths.iter().map(PathBuf::from).collect(),
            attrs: Default::default(),
        }
    }

    #[test]
    fn accepts_plain_svg_names() {
        for name in [
            "col-red-500-center.svg",
            "col-red-500-left.svg",
            "a.SVG",
            "x-1_2.svg",
        ] {
            assert!(validate_name(name).is_ok(), "devrait accepter {name}");
        }
    }

    #[test]
    fn rejects_traversal_and_non_svg_names() {
        for name in [
            "",
            "..",
            "../secret.svg",
            "a/b.svg",
            "a\\b.svg",
            "C:evil.svg",
            ".hidden.svg",
            "notes.txt",
            "image.svg.exe",
            "a\0.svg",
        ] {
            assert!(validate_name(name).is_err(), "devrait refuser {name:?}");
        }
    }

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("geotag-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("répertoire de test");
        dir
    }

    #[test]
    fn write_list_read_roundtrip() {
        let dir = temp_dir("roundtrip");

        write_in_dir(&dir, "col-red-500-center.svg", "<svg/>").expect("écriture SVG");
        fs::write(dir.join("ignore.txt"), "x").expect("écriture non-svg");

        assert_eq!(
            list_in_dir(&dir).expect("liste"),
            vec!["col-red-500-center.svg"]
        );
        assert_eq!(
            read_in_dir(&dir, "col-red-500-center.svg").expect("lecture"),
            "<svg/>"
        );

        assert!(read_in_dir(&dir, "../secret.svg").is_err());
        assert!(read_in_dir(&dir, "/etc/passwd").is_err());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn etiquettes_path_uses_visugps2_namespace() {
        let path = etiquettes_path().expect("chemin résolvable");
        let tail: Vec<String> = path
            .iter()
            .rev()
            .take(2)
            .map(|part| part.to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            tail,
            vec![ETIQUETTES_FOLDER.to_string(), DATA_NAMESPACE.to_string()]
        );
    }

    #[test]
    fn detects_create_and_modify_only() {
        let created = event(EventKind::Create(CreateKind::File), &["/tmp/a.svg"]);
        assert_eq!(change_kind(&created), Some("created"));

        let modified = event(EventKind::Modify(ModifyKind::Any), &["/tmp/a.svg"]);
        assert_eq!(change_kind(&modified), Some("modified"));

        let removed = event(EventKind::Remove(RemoveKind::File), &["/tmp/a.svg"]);
        assert_eq!(change_kind(&removed), None);
    }

    #[test]
    fn filters_svg_paths_only() {
        let root = Path::new("/tmp/etiquettes");
        let evt = event(
            EventKind::Create(CreateKind::File),
            &[
                "/tmp/etiquettes/a.svg",
                "/tmp/etiquettes/b.txt",
                "/tmp/etiquettes/sub/c.SVG",
                "/tmp/etiquettes/.hidden.svg",
                "/tmp/etiquettes/.DS_Store",
                "/tmp/elsewhere/d.svg",
            ],
        );
        assert_eq!(
            svg_names(&evt, root),
            vec!["a.svg".to_string(), "sub/c.SVG".to_string()]
        );
    }

    #[test]
    fn validates_relative_event_paths() {
        for name in ["a.svg", "sub/a.svg", "a/b/c.SVG"] {
            assert!(validate_relative_svg(name), "devrait accepter {name}");
        }
        for name in [
            "",
            "a.txt",
            "../a.svg",
            "sub/../../a.svg",
            ".hidden/a.svg",
            "a/.b.svg",
            "C:/a.svg",
        ] {
            assert!(!validate_relative_svg(name), "devrait refuser {name:?}");
        }
    }

    #[test]
    fn accepts_absolute_target_dirs_only() {
        let dir = temp_dir("target");
        let resolved =
            resolve_target_dir(Some(dir.to_string_lossy().into_owned())).expect("chemin absolu");
        assert_eq!(resolved, dir);

        assert!(resolve_target_dir(Some("relative/etiquettes".to_string())).is_err());
        assert!(resolve_target_dir(Some("   ".to_string())).is_ok());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn writes_and_lists_in_subdirectories() {
        let root = temp_dir("subdir");
        let sub = root.join("cols").join("2026");

        write_in_dir(&sub, "col.svg", "<svg/>").expect("écriture dans un sous-dossier");
        assert_eq!(list_in_dir(&sub).expect("liste"), vec!["col.svg"]);
        assert_eq!(read_in_dir(&sub, "col.svg").expect("lecture"), "<svg/>");

        // Le parent du fichier doit rester exactement le dossier cible.
        assert!(read_in_dir(&sub, "../col.svg").is_err());

        let _ = fs::remove_dir_all(&root);
    }
}
