mod schema;

use std::{
    fs,
    path::{Path, PathBuf},
};

use chrono::Utc;
use directories::ProjectDirs;
use rusqlite::Connection;

use crate::erreur::ErreurApplication;

pub fn chemin_base_de_donnees() -> PathBuf {
    let project_dirs = ProjectDirs::from("org", "Emmanuel", "Emmanuel")
        .expect("Impossible de determiner le dossier de donnees de l'application");
    project_dirs.data_dir().join("emmanuel.db")
}

pub fn obtenir_connexion() -> Result<Connection, ErreurApplication> {
    let path = chemin_base_de_donnees();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    Ok(Connection::open(path)?)
}

pub fn initialiser_si_besoin(connection: &Connection) -> Result<(), ErreurApplication> {
    let exists: bool = connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'version_schema')",
        [],
        |row| row.get(0),
    )?;

    if !exists {
        schema::creer_tables(connection)?;
        return Ok(());
    }

    let version = connection
        .query_row("SELECT version FROM version_schema WHERE id = 1", [], |row| {
            row.get::<_, i32>(0)
        })
        .unwrap_or(0);
    schema::appliquer_migrations(connection, version)
}

pub fn lire_reglage(
    connection: &Connection,
    key: &str,
) -> Result<Option<String>, ErreurApplication> {
    let result = connection.query_row(
        "SELECT valeur FROM reglages WHERE cle = ?1",
        [key],
        |row| row.get(0),
    );
    match result {
        Ok(value) => Ok(Some(value)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(error) => Err(error.into()),
    }
}

pub fn ecrire_reglage(
    connection: &Connection,
    key: &str,
    value: &str,
) -> Result<(), ErreurApplication> {
    connection.execute(
        "INSERT INTO reglages (cle, valeur) VALUES (?1, ?2)
         ON CONFLICT(cle) DO UPDATE SET valeur = excluded.valeur",
        [key, value],
    )?;
    Ok(())
}

pub fn sauvegarder_copie(destination: &Path) -> Result<PathBuf, ErreurApplication> {
    fs::create_dir_all(destination)?;
    let timestamp = Utc::now().format("%Y%m%d-%H%M%S");
    let target = destination.join(format!("emmanuel-{timestamp}.db"));
    fs::copy(chemin_base_de_donnees(), &target)?;
    Ok(target)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initialise_et_licke_reglages() {
        let connection = Connection::open_in_memory().unwrap();
        initialiser_si_besoin(&connection).unwrap();
        assert_eq!(lire_reglage(&connection, "absente").unwrap(), None);
        ecrire_reglage(&connection, "theme", "sombre").unwrap();
        assert_eq!(
            lire_reglage(&connection, "theme").unwrap(),
            Some("sombre".to_string())
        );
    }
}
