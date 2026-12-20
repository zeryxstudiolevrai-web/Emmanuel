use chrono::Utc;
use rusqlite::{Connection, params};

use crate::{bible::Verset, erreur::ErreurApplication};

#[derive(Clone, Debug)]
pub enum TypeAnnotation {
    Surlignage { couleur: String, debut: Option<i32>, fin: Option<i32> },
    PostIt { contenu: String },
    Note { titre: String, contenu: String },
}

#[derive(Clone, Debug)]
pub struct Annotation {
    pub id: i64,
    pub edition: String,
    pub verset: Option<Verset>,
    pub type_annotation: TypeAnnotation,
    pub date_creation: String,
}

pub fn ajouter_annotation(
    connection: &Connection,
    edition: &str,
    livre_id: i64,
    chapitre: i32,
    verset: i32,
    annotation: &TypeAnnotation,
) -> Result<i64, ErreurApplication> {
    let date = Utc::now().to_rfc3339();
    let id = match annotation {
        TypeAnnotation::Surlignage { couleur, debut, fin } => connection.execute(
            "INSERT INTO surlignages
             (edition, livre_id, chapitre, verset, couleur, debut_portion, fin_portion, date_creation)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
            params![edition, livre_id, chapitre, verset, couleur, debut, fin, date],
        ).map(|_| connection.last_insert_rowid())?,
        TypeAnnotation::PostIt { contenu } => connection.execute(
            "INSERT INTO postits (edition, livre_id, chapitre, verset, contenu, date_creation)
             VALUES (?1,?2,?3,?4,?5,?6)",
            params![edition, livre_id, chapitre, verset, contenu, date],
        ).map(|_| connection.last_insert_rowid())?,
        TypeAnnotation::Note { titre, contenu } => connection.execute(
            "INSERT INTO notes
             (edition, livre_id, chapitre, verset, titre, contenu, date_creation)
             VALUES (?1,?2,?3,?4,?5,?6,?7)",
            params![edition, livre_id, chapitre, verset, titre, contenu, date],
        ).map(|_| connection.last_insert_rowid())?,
    };
    Ok(id)
}

pub fn exporter_annotations(connection: &Connection, destination: &std::path::Path) -> Result<(), ErreurApplication> {
    let mut statement = connection.prepare(
        "SELECT l.nom, n.chapitre, n.verset, n.titre, n.contenu
         FROM notes n JOIN livres l ON l.id = n.livre_id
         ORDER BY l.ordre_affichage, n.chapitre, n.verset, n.date_creation",
    )?;
    let rows = statement.query_map([], |row| {
        Ok(format!(
            "{} {}:{} - {}: {}\n",
            row.get::<_, String>(0)?,
            row.get::<_, i32>(1)?,
            row.get::<_, i32>(2)?,
            row.get::<_, String>(3)?,
            row.get::<_, String>(4)?
        ))
    })?;
    let mut text = String::new();
    for row in rows {
        text.push_str(&row?);
    }
    std::fs::write(destination, text)?;
    Ok(())
}
