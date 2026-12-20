use rusqlite::Connection;

use crate::{bible::Verset, erreur::ErreurApplication};

#[derive(Clone, Debug)]
pub struct Lieu {
    pub id: i64,
    pub nom_antique: String,
    pub nom_moderne: Option<String>,
    pub latitude: f64,
    pub longitude: f64,
    pub description: String,
}

pub fn lieux_du_verset(
    connection: &Connection,
    livre_id: i64,
    chapitre: i32,
    verset: i32,
) -> Result<Vec<Lieu>, ErreurApplication> {
    let mut statement = connection.prepare(
        "SELECT l.id, l.nom_antique, l.nom_moderne, l.latitude, l.longitude, l.description
         FROM lieux l JOIN lieu_verset lv ON lv.lieu_id = l.id
         WHERE lv.livre_id = ?1 AND lv.chapitre = ?2 AND lv.verset = ?3",
    )?;
    let rows = statement.query_map(rusqlite::params![livre_id, chapitre, verset], |row| {
        Ok(Lieu {
            id: row.get(0)?,
            nom_antique: row.get(1)?,
            nom_moderne: row.get(2)?,
            latitude: row.get(3)?,
            longitude: row.get(4)?,
            description: row.get(5)?,
        })
    })?;
    rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}

pub fn versets_du_lieu(
    connection: &Connection,
    edition: &str,
    lieu_id: i64,
) -> Result<Vec<Verset>, ErreurApplication> {
    let mut statement = connection.prepare(
        "SELECT l.nom, lv.chapitre, lv.verset, v.texte
         FROM lieu_verset lv
         JOIN livres l ON l.id = lv.livre_id
         JOIN versets v ON v.livre_id = lv.livre_id
           AND v.chapitre = lv.chapitre AND v.numero = lv.verset
           AND v.edition = ?1
         WHERE lv.lieu_id = ?2",
    )?;
    let rows = statement.query_map(rusqlite::params![edition, lieu_id], |row| {
        Ok(Verset {
            livre: row.get(0)?,
            chapitre: row.get(1)?,
            numero: row.get(2)?,
            texte: row.get(3)?,
        })
    })?;
    rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}
