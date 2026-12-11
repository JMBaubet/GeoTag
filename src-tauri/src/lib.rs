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

/// Liste triée des fichiers `.svg` du répertoire, créé au besoin.
#[tauri::command]
async fn list_etiquettes() -> Result<Vec<String>, String> {
    list_in_dir(&etiquettes_path()?)
}

/// Contenu texte d'une étiquette existante.
#[tauri::command]
async fn read_etiquette(name: String) -> Result<String, String> {
    read_in_dir(&etiquettes_path()?, &name)
}

/// Écrit (ou remplace) une étiquette dans le répertoire partagé.
#[tauri::command]
async fn write_etiquette(name: String, content: String) -> Result<(), String> {
    write_in_dir(&etiquettes_path()?, &name, &content)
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

            if let Err(err) = watcher.watch(&dir, RecursiveMode::NonRecursive) {
                eprintln!(
                    "[etiquettes] surveillance impossible de {} : {err}",
                    dir.display()
                );
                return;
            }

            eprintln!("[etiquettes] surveillance active : {}", dir.display());

            while !stop.load(Ordering::Relaxed) {
                match rx.recv_timeout(Duration::from_millis(400)) {
                    Ok(Ok(event)) => emit_changes(&app, &event),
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
fn emit_changes(app: &tauri::AppHandle, event: &Event) {
    let Some(kind) = change_kind(event) else {
        return;
    };
    for name in svg_names(event) {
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

/// Noms de fichiers `.svg` valides portés par un événement notify.
fn svg_names(event: &Event) -> Vec<String> {
    event
        .paths
        .iter()
        .filter_map(|path| path.file_name().and_then(|n| n.to_str()))
        .filter(|name| validate_name(name).is_ok())
        .map(str::to_string)
        .collect()
}

/// Point d'entrée appelé par `main.rs`.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let stop = Arc::new(AtomicBool::new(false));
    let stop_for_setup = Arc::clone(&stop);

    let app = tauri::Builder::default()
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
        let evt = event(
            EventKind::Create(CreateKind::File),
            &[
                "/tmp/a.svg",
                "/tmp/b.txt",
                "/tmp/sub/c.SVG",
                "/tmp/.hidden.svg",
                "/tmp/.DS_Store",
            ],
        );
        assert_eq!(
            svg_names(&evt),
            vec!["a.svg".to_string(), "c.SVG".to_string()]
        );
    }
}
