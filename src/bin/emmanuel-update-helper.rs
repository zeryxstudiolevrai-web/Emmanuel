#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::Duration,
};

fn main() {
    if let Err(error) = run() {
        report_error(&error);
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let mut args = env::args_os().skip(1);
    if args.next().as_deref() != Some(std::ffi::OsStr::new("--apply")) {
        return Err("Arguments de mise a jour invalides".into());
    }
    let current_exe = PathBuf::from(args.next().ok_or("Executable actuel manquant")?);
    let staged_exe = PathBuf::from(args.next().ok_or("Nouvel executable manquant")?);
    let backup_exe = PathBuf::from(args.next().ok_or("Chemin de sauvegarde manquant")?);
    if args.next().is_some() {
        return Err("Arguments de mise a jour invalides".into());
    }
    validate_paths(&current_exe, &staged_exe, &backup_exe)?;

    let mut moved_old_exe = false;
    for _ in 0..120 {
        match fs::rename(&current_exe, &backup_exe) {
            Ok(()) => {
                moved_old_exe = true;
                break;
            }
            Err(_) => thread::sleep(Duration::from_millis(500)),
        }
    }
    if !moved_old_exe {
        return Err("Impossible de remplacer le programme apres sa fermeture".into());
    }

    if let Err(error) = fs::rename(&staged_exe, &current_exe) {
        let rollback = fs::rename(&backup_exe, &current_exe);
        return Err(match rollback {
            Ok(()) => format!("Installation impossible; ancienne version restauree: {error}"),
            Err(rollback_error) => format!(
                "Echec d'installation ({error}) et de restauration ({rollback_error}); sauvegarde: {}",
                backup_exe.display()
            ),
        });
    }

    if let Err(error) = Command::new(&current_exe).spawn() {
        let failed_exe = current_exe.with_extension("exe.failed-update");
        let moved_new = fs::rename(&current_exe, &failed_exe);
        let restored = fs::rename(&backup_exe, &current_exe);
        return Err(format!(
            "La nouvelle version n'a pas pu demarrer ({error}); remplacement: {moved_new:?}; restauration: {restored:?}"
        ));
    }
    Ok(())
}

fn validate_paths(current: &Path, staged: &Path, backup: &Path) -> Result<(), String> {
    let current_dir = current
        .parent()
        .ok_or("Dossier d'installation introuvable")?;
    let staging_dir = staged.parent().ok_or("Dossier temporaire introuvable")?;
    let staging_name = staging_dir
        .file_name()
        .and_then(std::ffi::OsStr::to_str)
        .unwrap_or_default();
    if !current
        .file_name()
        .and_then(std::ffi::OsStr::to_str)
        .is_some_and(|name| name.eq_ignore_ascii_case("emmanuel.exe"))
        || !staged
            .file_name()
            .and_then(std::ffi::OsStr::to_str)
            .is_some_and(|name| name.eq_ignore_ascii_case("emmanuel.exe"))
        || backup.parent() != Some(current_dir)
        || staging_dir.parent() != Some(current_dir)
        || !staging_name.starts_with(".emmanuel-update-")
    {
        return Err("Chemins d'installation invalides".into());
    }
    if !staged.exists() || !current_dir.is_dir() {
        return Err("Fichiers necessaires a l'installation introuvables".into());
    }
    Ok(())
}

fn report_error(error: &str) {
    if let Some(data_dir) = directories::ProjectDirs::from("org", "Emmanuel", "Emmanuel") {
        let log_path = data_dir.data_local_dir().join("update-error.log");
        if let Some(parent) = log_path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(&log_path, format!("{error}\n"));
    }
    #[cfg(windows)]
    unsafe {
        use windows::{
            core::{HSTRING, PCWSTR},
            Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK},
        };
        let title = HSTRING::from("Emmanuel - echec de mise a jour");
        let message = HSTRING::from(error);
        let _ = MessageBoxW(
            None,
            PCWSTR(message.as_ptr()),
            PCWSTR(title.as_ptr()),
            MB_OK | MB_ICONERROR,
        );
    }
    let _ = notify_rust::Notification::new()
        .summary("Emmanuel - echec de mise a jour")
        .body(error)
        .show();
}
