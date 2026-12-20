use rusqlite::Connection;

use crate::{bible::Verset, erreur::ErreurApplication};

pub fn liste_des_livres(connection: &Connection) -> Result<Vec<String>, ErreurApplication> {
    let mut statement = connection.prepare(
        "SELECT nom FROM livres ORDER BY ordre_affichage",
    )?;
    let rows = statement.query_map([], |row| row.get(0))?;
    rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}

pub fn versets_du_chapitre(
    connection: &Connection,
    edition: &str,
    livre: &str,
    chapitre: i32,
) -> Result<Vec<Verset>, ErreurApplication> {
    let mut statement = connection.prepare(
        "SELECT l.nom, v.chapitre, v.numero, v.texte
         FROM versets v JOIN livres l ON l.id = v.livre_id
         WHERE v.edition = ?1 AND l.nom = ?2 AND v.chapitre = ?3
         ORDER BY v.numero",
    )?;
    let rows = statement.query_map(rusqlite::params![edition, livre, chapitre], |row| {
        Ok(Verset {
            livre: row.get(0)?,
            chapitre: row.get(1)?,
            numero: row.get(2)?,
            texte: row.get(3)?,
        })
    })?;
    rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}

pub fn verset_par_reference(
    connection: &Connection,
    edition: &str,
    livre: &str,
    chapitre: i32,
    numero: i32,
) -> Result<Option<Verset>, ErreurApplication> {
    let result = connection.query_row(
        "SELECT l.nom, v.chapitre, v.numero, v.texte
         FROM versets v JOIN livres l ON l.id = v.livre_id
         WHERE v.edition = ?1 AND l.nom = ?2 AND v.chapitre = ?3 AND v.numero = ?4",
        rusqlite::params![edition, livre, chapitre, numero],
        |row| {
            Ok(Verset {
                livre: row.get(0)?,
                chapitre: row.get(1)?,
                numero: row.get(2)?,
                texte: row.get(3)?,
            })
        },
    );
    match result {
        Ok(verset) => Ok(Some(verset)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(error) => Err(error.into()),
    }
}

pub fn rechercher_mot_cle(
    connection: &Connection,
    edition: &str,
    query: &str,
) -> Result<Vec<Verset>, ErreurApplication> {
    let mut statement = connection.prepare(
        "SELECT livre, chapitre, numero, texte
         FROM versets_fts
         WHERE versets_fts MATCH ?1 AND edition = ?2
         LIMIT 500",
    )?;
    let rows = statement.query_map([query, edition], |row| {
        Ok(Verset {
            livre: row.get(0)?,
            chapitre: row.get(1)?,
            numero: row.get(2)?,
            texte: row.get(3)?,
        })
    })?;
    rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}
