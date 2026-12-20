use std::collections::HashSet;
use std::{fs, path::Path};

use rusqlite::{params, Connection};
use serde::Deserialize;

use crate::erreur::ErreurApplication;

#[derive(Deserialize)]
pub struct ImportedBook {
    pub nom: String,
    pub testament: String,
    pub ordre_affichage: i32,
}

#[derive(Deserialize)]
pub struct ImportDocument {
    pub edition: String,
    pub livres: Vec<ImportedBook>,
    pub versets: Vec<VersetImport>,
}

#[derive(Deserialize)]
pub struct VersetImport {
    pub livre: String,
    pub chapitre: i32,
    pub numero: i32,
    pub texte: String,
}

pub fn importer_si_necessaire(
    connection: &Connection,
    edition: &str,
    source: &Path,
) -> Result<bool, ErreurApplication> {
    let count: i64 = connection.query_row(
        "SELECT COUNT(*) FROM versets WHERE edition = ?1",
        [edition],
        |row| row.get(0),
    )?;
    if count > 0 {
        return Ok(false);
    }
    let document = lire_fichier_source(source)?;
    if document.edition != edition {
        return Err(ErreurApplication::Validation(format!(
            "Le fichier declare l'edition {}, mais {} etait attendu",
            document.edition, edition
        )));
    }
    if document.livres.is_empty() || document.versets.is_empty() {
        return Err(ErreurApplication::Validation(
            "Le fichier ne contient aucun livre ou verset".into(),
        ));
    }
    let book_names: HashSet<&str> = document
        .livres
        .iter()
        .map(|book| book.nom.as_str())
        .collect();
    for verse in &document.versets {
        if !book_names.contains(verse.livre.as_str())
            || verse.chapitre < 1
            || verse.numero < 1
            || verse.texte.trim().is_empty()
        {
            return Err(ErreurApplication::Validation(
                "Le fichier contient un verset invalide".into(),
            ));
        }
    }
    inserer_versets(connection, edition, &document.livres, &document.versets)?;
    Ok(true)
}

pub fn lire_fichier_source(source: &Path) -> Result<ImportDocument, ErreurApplication> {
    let text = fs::read_to_string(source)?;
    Ok(serde_json::from_str(&text)?)
}

pub fn inserer_versets(
    connection: &Connection,
    edition: &str,
    livres: &[ImportedBook],
    versets: &[VersetImport],
) -> Result<(), ErreurApplication> {
    let transaction = connection.unchecked_transaction()?;
    transaction.execute("DELETE FROM versets_fts WHERE edition = ?1", [edition])?;
    for livre in livres {
        transaction.execute(
            "INSERT OR IGNORE INTO livres (nom, testament, ordre_affichage)
             VALUES (?1, ?2, ?3)",
            params![livre.nom, livre.testament, livre.ordre_affichage],
        )?;
    }

    for verset in versets {
        let livre_id: i64 = transaction.query_row(
            "SELECT id FROM livres WHERE nom = ?1",
            [verset.livre.as_str()],
            |row| row.get(0),
        )?;
        transaction.execute(
            "INSERT OR REPLACE INTO versets
             (edition, livre_id, chapitre, numero, texte)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                edition,
                livre_id,
                verset.chapitre,
                verset.numero,
                verset.texte
            ],
        )?;
        transaction.execute(
            "INSERT INTO versets_fts (texte, edition, livre, chapitre, numero)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                verset.texte,
                edition,
                verset.livre,
                verset.chapitre,
                verset.numero
            ],
        )?;
    }
    transaction.commit()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{db, erreur::ErreurApplication};
    use rusqlite::Connection;
    use std::{fs, time::SystemTime};

    fn write_temp_source(content: &str) -> std::path::PathBuf {
        let unique = SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "emmanuel-import-{}-{unique}.json",
            std::process::id()
        ));
        fs::write(&path, content).unwrap();
        path
    }

    #[test]
    fn refuses_a_source_for_a_different_edition() {
        let connection = Connection::open_in_memory().unwrap();
        db::initialiser_si_besoin(&connection).unwrap();
        let source = write_temp_source(
            r#"{"edition":"catholique","livres":[{"nom":"Jean","testament":"nouveau","ordre_affichage":1}],"versets":[{"livre":"Jean","chapitre":1,"numero":1,"texte":"Texte"}]}"#,
        );

        let result = importer_si_necessaire(&connection, "protestante", &source);
        fs::remove_file(source).unwrap();

        assert!(matches!(result, Err(ErreurApplication::Validation(_))));
    }

    #[test]
    fn refuses_verses_with_unknown_books_or_invalid_numbers() {
        let connection = Connection::open_in_memory().unwrap();
        db::initialiser_si_besoin(&connection).unwrap();
        let source = write_temp_source(
            r#"{"edition":"protestante","livres":[{"nom":"Jean","testament":"nouveau","ordre_affichage":1}],"versets":[{"livre":"Inconnu","chapitre":0,"numero":0,"texte":""}]}"#,
        );

        let result = importer_si_necessaire(&connection, "protestante", &source);
        fs::remove_file(source).unwrap();

        assert!(matches!(result, Err(ErreurApplication::Validation(_))));
    }
}
