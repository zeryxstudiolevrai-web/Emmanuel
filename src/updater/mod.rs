use std::{
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
    process::Command,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver},
        Arc,
    },
    thread,
    time::Duration,
};

use base64::{engine::general_purpose::STANDARD, Engine};
use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::{crypto, db, erreur::ErreurApplication};

pub const MANIFEST_URL: &str =
    "https://zeryxstudiolevrai-web.github.io/Emmanuel/updates/stable.json";
const RELEASE_ASSET_PREFIX: &str =
    "https://github.com/zeryxstudiolevrai-web/Emmanuel/releases/download/";
const MAX_MANIFEST_BYTES: u64 = 128 * 1024;
const MAX_SIGNATURE_BYTES: u64 = 4 * 1024;
const MAX_PACKAGE_BYTES: u64 = 512 * 1024 * 1024;
const MAX_PACKAGE_FILE_BYTES: u64 = 256 * 1024 * 1024;
const UPDATE_INTERVAL: Duration = Duration::from_secs(10 * 60);
const EXPECTED_PACKAGE_FILES: [&str; 3] =
    ["emmanuel.exe", "emmanuel-update-helper.exe", "version.txt"];

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InfoVersion {
    pub version: String,
    pub url: String,
    pub sha256: String,
    pub notes: String,
}

#[derive(Debug)]
pub enum EvenementMiseAJour {
    Disponible(InfoVersion),
    Aucune,
    Desactivee,
    Erreur(String),
}

pub fn demarrer_surveillance(active: Arc<AtomicBool>) -> Receiver<EvenementMiseAJour> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        if crypto::cle_publique_integree().is_none() {
            let _ = sender.send(EvenementMiseAJour::Desactivee);
            return;
        }

        loop {
            if !active.load(Ordering::Relaxed) {
                thread::sleep(Duration::from_secs(1));
                continue;
            }

            let event = match verifier_version_disponible(MANIFEST_URL) {
                Ok(Some(info)) => EvenementMiseAJour::Disponible(info),
                Ok(None) => EvenementMiseAJour::Aucune,
                Err(error) => EvenementMiseAJour::Erreur(error.to_string()),
            };
            if sender.send(event).is_err() {
                return;
            }

            for _ in 0..UPDATE_INTERVAL.as_secs() {
                if !active.load(Ordering::Relaxed) {
                    break;
                }
                thread::sleep(Duration::from_secs(1));
            }
        }
    });
    receiver
}

pub fn verifier_version_disponible(
    manifest_url: &str,
) -> Result<Option<InfoVersion>, ErreurApplication> {
    if crypto::cle_publique_integree().is_none() {
        return Err(ErreurApplication::Validation(
            "La cle publique de mise a jour n'est pas configuree".into(),
        ));
    }
    if manifest_url != MANIFEST_URL {
        return Err(ErreurApplication::Validation(
            "URL de manifeste non autorisee".into(),
        ));
    }

    let client = client_http()?;
    let manifest = read_limited(
        client.get(manifest_url).send()?.error_for_status()?,
        MAX_MANIFEST_BYTES,
        "Le manifeste de mise a jour est trop volumineux",
    )?;

    let signature_bytes = read_limited(
        client
            .get(format!("{manifest_url}.sig"))
            .send()?
            .error_for_status()?,
        MAX_SIGNATURE_BYTES,
        "La signature du manifeste est trop volumineuse",
    )?;
    let signature_text = std::str::from_utf8(&signature_bytes)
        .map_err(|_| ErreurApplication::Validation("Signature du manifeste invalide".into()))?;
    let signature = STANDARD
        .decode(signature_text.trim())
        .map_err(|_| ErreurApplication::Validation("Signature du manifeste invalide".into()))?;
    if !crypto::verifier_signature(&manifest, &signature) {
        return Err(ErreurApplication::Validation(
            "La signature du manifeste ne correspond pas".into(),
        ));
    }

    let info: InfoVersion = serde_json::from_slice(&manifest)?;
    valider_info_version(&info)?;
    let installed = Version::parse(env!("CARGO_PKG_VERSION")).map_err(|error| {
        ErreurApplication::Validation(format!("Version installee invalide: {error}"))
    })?;
    let available = Version::parse(&info.version).map_err(|error| {
        ErreurApplication::Validation(format!("Version disponible invalide: {error}"))
    })?;

    Ok((available > installed).then_some(info))
}

fn valider_info_version(info: &InfoVersion) -> Result<(), ErreurApplication> {
    if !info.url.starts_with(RELEASE_ASSET_PREFIX) {
        return Err(ErreurApplication::Validation(
            "Le paquet doit provenir des GitHub Releases officielles".into(),
        ));
    }
    if info.sha256.len() != 64 || !info.sha256.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(ErreurApplication::Validation(
            "Empreinte SHA-256 invalide dans le manifeste".into(),
        ));
    }
    if info.notes.len() > 20_000 {
        return Err(ErreurApplication::Validation(
            "Les notes de mise a jour sont trop longues".into(),
        ));
    }
    Version::parse(&info.version).map_err(|error| {
        ErreurApplication::Validation(format!("Version disponible invalide: {error}"))
    })?;
    Ok(())
}

pub fn telecharger_paquet(info: &InfoVersion, destination: &Path) -> Result<(), ErreurApplication> {
    valider_info_version(info)?;
    let client = client_download()?;
    let mut response = client.get(&info.url).send()?.error_for_status()?;
    if response
        .content_length()
        .is_some_and(|length| length > MAX_PACKAGE_BYTES)
    {
        return Err(ErreurApplication::Validation(
            "Le paquet de mise a jour depasse la taille maximale".into(),
        ));
    }
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent)?;
    }

    let mut file = File::create(destination)?;
    let mut buffer = [0_u8; 16 * 1024];
    let mut total = 0_u64;
    loop {
        let count = response.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        total = total.saturating_add(count as u64);
        if total > MAX_PACKAGE_BYTES {
            return Err(ErreurApplication::Validation(
                "Le paquet de mise a jour depasse la taille maximale".into(),
            ));
        }
        file.write_all(&buffer[..count])?;
    }
    file.sync_all()?;

    let digest = hash_file(destination)?;
    if !digest.eq_ignore_ascii_case(&info.sha256) {
        return Err(ErreurApplication::Validation(
            "L'empreinte SHA-256 du paquet ne correspond pas".into(),
        ));
    }
    Ok(())
}

pub fn installer_mise_a_jour(
    info: &InfoVersion,
    backup_destination: &Path,
) -> Result<PathBuf, ErreurApplication> {
    #[cfg(not(windows))]
    {
        let _ = (info, backup_destination);
        Err(ErreurApplication::Generic(
            "L'installation automatique est actuellement reservee a Windows".into(),
        ))
    }

    #[cfg(windows)]
    {
        let current_exe = std::env::current_exe()?;
        let install_dir = current_exe.parent().ok_or_else(|| {
            ErreurApplication::Generic("Dossier d'installation introuvable".into())
        })?;
        let staging_dir = install_dir.join(format!(
            ".emmanuel-update-{}-{}",
            info.version,
            std::process::id()
        ));
        fs::create_dir(&staging_dir)?;

        let package_path = staging_dir.join("update.emm");
        telecharger_paquet(info, &package_path)?;
        extraire_paquet(&package_path, &staging_dir, &info.version)?;

        let backup_database = db::sauvegarder_copie(backup_destination)?;
        let staged_exe = staging_dir.join("emmanuel.exe");
        let staged_helper = staging_dir.join("emmanuel-update-helper.exe");
        let backup_exe = install_dir.join(format!("emmanuel.exe.previous-{}", std::process::id()));

        Command::new(staged_helper)
            .arg("--apply")
            .arg(&current_exe)
            .arg(&staged_exe)
            .arg(&backup_exe)
            .spawn()?;

        Ok(backup_database)
    }
}

#[cfg(windows)]
fn extraire_paquet(
    package_path: &Path,
    staging_dir: &Path,
    expected_version: &str,
) -> Result<(), ErreurApplication> {
    use std::io::Read;
    use zip::ZipArchive;

    let package = File::open(package_path)?;
    let mut archive = ZipArchive::new(package)
        .map_err(|error| ErreurApplication::Validation(format!("Paquet .emm invalide: {error}")))?;
    if archive.len() != EXPECTED_PACKAGE_FILES.len() {
        return Err(ErreurApplication::Validation(
            "Le paquet .emm ne contient pas les fichiers attendus".into(),
        ));
    }
    for name in archive.file_names() {
        if !EXPECTED_PACKAGE_FILES.contains(&name) {
            return Err(ErreurApplication::Validation(format!(
                "Fichier inattendu dans le paquet: {name}"
            )));
        }
    }

    let mut version_file = archive.by_name("version.txt").map_err(|error| {
        ErreurApplication::Validation(format!("Version absente du paquet: {error}"))
    })?;
    if !version_file.is_file() || version_file.size() > 64 {
        return Err(ErreurApplication::Validation(
            "Fichier de version invalide dans le paquet".into(),
        ));
    }
    let mut version_text = String::new();
    version_file.read_to_string(&mut version_text)?;
    if version_text.trim() != expected_version {
        return Err(ErreurApplication::Validation(
            "La version du paquet ne correspond pas au manifeste".into(),
        ));
    }
    drop(version_file);

    for name in ["emmanuel.exe", "emmanuel-update-helper.exe"] {
        let mut entry = archive.by_name(name).map_err(|error| {
            ErreurApplication::Validation(format!("Fichier {name} absent du paquet: {error}"))
        })?;
        if !entry.is_file() || entry.size() == 0 || entry.size() > MAX_PACKAGE_FILE_BYTES {
            return Err(ErreurApplication::Validation(format!(
                "Fichier {name} invalide dans le paquet"
            )));
        }
        let mut output = File::create(staging_dir.join(name))?;
        std::io::copy(&mut entry, &mut output)?;
        output.sync_all()?;
    }
    Ok(())
}

fn client_http() -> Result<reqwest::blocking::Client, ErreurApplication> {
    Ok(reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(20))
        .user_agent(concat!("Emmanuel/", env!("CARGO_PKG_VERSION")))
        .build()?)
}

fn client_download() -> Result<reqwest::blocking::Client, ErreurApplication> {
    Ok(reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(5 * 60))
        .user_agent(concat!("Emmanuel/", env!("CARGO_PKG_VERSION")))
        .build()?)
}

fn read_limited(
    response: reqwest::blocking::Response,
    max_bytes: u64,
    error_message: &str,
) -> Result<Vec<u8>, ErreurApplication> {
    if response
        .content_length()
        .is_some_and(|length| length > max_bytes)
    {
        return Err(ErreurApplication::Validation(error_message.into()));
    }

    let mut bytes = Vec::new();
    response.take(max_bytes + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > max_bytes {
        return Err(ErreurApplication::Validation(error_message.into()));
    }
    Ok(bytes)
}

fn hash_file(path: &Path) -> Result<String, ErreurApplication> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0_u8; 16 * 1024];
    loop {
        let count = file.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        hasher.update(&buffer[..count]);
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, io::Write, time::SystemTime};

    #[test]
    fn refuses_untrusted_asset_urls() {
        let info = InfoVersion {
            version: "0.2.0".into(),
            url: "https://example.com/update.emm".into(),
            sha256: "a".repeat(64),
            notes: String::new(),
        };
        assert!(valider_info_version(&info).is_err());
    }

    #[test]
    fn refuses_malformed_hashes() {
        let info = InfoVersion {
            version: "0.2.0".into(),
            url: format!("{RELEASE_ASSET_PREFIX}v0.2.0/Emmanuel.emm"),
            sha256: "not-a-hash".into(),
            notes: String::new(),
        };
        assert!(valider_info_version(&info).is_err());
    }

    #[test]
    fn accepts_a_valid_release_asset() {
        let info = InfoVersion {
            version: "0.2.0".into(),
            url: format!("{RELEASE_ASSET_PREFIX}v0.2.0/Emmanuel-windows-x64.emm"),
            sha256: "a".repeat(64),
            notes: "Corrections".into(),
        };
        assert!(valider_info_version(&info).is_ok());
    }

    #[cfg(windows)]
    #[test]
    fn extracts_only_the_expected_files_from_a_signed_package() {
        use zip::{write::SimpleFileOptions, ZipWriter};

        let test_root = temp_test_dir();
        let root = test_root.join("stage");
        fs::create_dir_all(&root).unwrap();
        let package_path = root.join("test.emm");
        let mut archive = ZipWriter::new(File::create(&package_path).unwrap());
        for (name, contents) in [
            ("emmanuel.exe", b"app".as_slice()),
            ("emmanuel-update-helper.exe", b"helper".as_slice()),
            ("version.txt", b"0.2.0".as_slice()),
        ] {
            archive
                .start_file(name, SimpleFileOptions::default())
                .unwrap();
            archive.write_all(contents).unwrap();
        }
        archive.finish().unwrap();

        extraire_paquet(&package_path, &root, "0.2.0").unwrap();

        assert_eq!(fs::read(root.join("emmanuel.exe")).unwrap(), b"app");
        assert_eq!(
            fs::read(root.join("emmanuel-update-helper.exe")).unwrap(),
            b"helper"
        );
        fs::remove_dir_all(test_root).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn rejects_unexpected_package_paths() {
        use zip::{write::SimpleFileOptions, ZipWriter};

        let test_root = temp_test_dir();
        let root = test_root.join("stage");
        fs::create_dir_all(&root).unwrap();
        let package_path = root.join("unsafe.emm");
        let mut archive = ZipWriter::new(File::create(&package_path).unwrap());
        for (name, contents) in [
            ("emmanuel.exe", b"app".as_slice()),
            ("emmanuel-update-helper.exe", b"helper".as_slice()),
            ("version.txt", b"0.2.0".as_slice()),
            ("../outside.txt", b"unsafe".as_slice()),
        ] {
            archive
                .start_file(name, SimpleFileOptions::default())
                .unwrap();
            archive.write_all(contents).unwrap();
        }
        archive.finish().unwrap();

        assert!(extraire_paquet(&package_path, &root, "0.2.0").is_err());
        assert!(!test_root.join("outside.txt").exists());
        fs::remove_dir_all(test_root).unwrap();
    }

    #[cfg(windows)]
    fn temp_test_dir() -> PathBuf {
        let unique = SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("emmanuel-update-test-{unique}"))
    }
}
