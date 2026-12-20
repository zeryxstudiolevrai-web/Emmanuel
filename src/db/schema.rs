use rusqlite::Connection;

use crate::erreur::ErreurApplication;

pub const VERSION_COURANTE: i32 = 1;

pub fn creer_tables(connection: &Connection) -> Result<(), ErreurApplication> {
    connection.execute_batch(
        r#"
        CREATE TABLE IF NOT EXISTS version_schema (
            id INTEGER PRIMARY KEY CHECK (id = 1),
            version INTEGER NOT NULL
        );

        CREATE TABLE IF NOT EXISTS editions (
            key TEXT PRIMARY KEY,
            nom TEXT NOT NULL,
            source TEXT NOT NULL,
            hash_sha256 TEXT
        );

        CREATE TABLE IF NOT EXISTS livres (
            id INTEGER PRIMARY KEY,
            nom TEXT NOT NULL UNIQUE,
            testament TEXT NOT NULL,
            ordre_affichage INTEGER NOT NULL UNIQUE
        );

        CREATE TABLE IF NOT EXISTS versets (
            id INTEGER PRIMARY KEY,
            edition TEXT NOT NULL,
            livre_id INTEGER NOT NULL,
            chapitre INTEGER NOT NULL,
            numero INTEGER NOT NULL,
            texte TEXT NOT NULL,
            FOREIGN KEY (livre_id) REFERENCES livres(id),
            UNIQUE (edition, livre_id, chapitre, numero)
        );

        CREATE VIRTUAL TABLE IF NOT EXISTS versets_fts USING fts5(
            texte,
            edition UNINDEXED,
            livre UNINDEXED,
            chapitre UNINDEXED,
            numero UNINDEXED
        );

        CREATE TABLE IF NOT EXISTS surlignages (
            id INTEGER PRIMARY KEY,
            edition TEXT NOT NULL,
            livre_id INTEGER NOT NULL,
            chapitre INTEGER NOT NULL,
            verset INTEGER NOT NULL,
            couleur TEXT NOT NULL,
            debut_portion INTEGER,
            fin_portion INTEGER,
            date_creation TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS postits (
            id INTEGER PRIMARY KEY,
            edition TEXT NOT NULL,
            livre_id INTEGER NOT NULL,
            chapitre INTEGER NOT NULL,
            verset INTEGER NOT NULL,
            contenu TEXT NOT NULL,
            date_creation TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS notes (
            id INTEGER PRIMARY KEY,
            edition TEXT NOT NULL,
            livre_id INTEGER,
            chapitre INTEGER,
            verset INTEGER,
            titre TEXT NOT NULL,
            contenu TEXT NOT NULL,
            date_creation TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS lieux (
            id INTEGER PRIMARY KEY,
            nom_antique TEXT NOT NULL,
            nom_moderne TEXT,
            latitude REAL NOT NULL,
            longitude REAL NOT NULL,
            description TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS lieu_verset (
            lieu_id INTEGER NOT NULL,
            livre_id INTEGER NOT NULL,
            chapitre INTEGER NOT NULL,
            verset INTEGER NOT NULL,
            PRIMARY KEY (lieu_id, livre_id, chapitre, verset)
        );

        CREATE TABLE IF NOT EXISTS cartes (
            id INTEGER PRIMARY KEY,
            nom TEXT NOT NULL UNIQUE,
            periode TEXT NOT NULL,
            image_path TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS carte_lieu (
            carte_id INTEGER NOT NULL,
            lieu_id INTEGER NOT NULL,
            x REAL,
            y REAL,
            PRIMARY KEY (carte_id, lieu_id)
        );

        CREATE TABLE IF NOT EXISTS rappels (
            id INTEGER PRIMARY KEY,
            titre TEXT NOT NULL,
            message TEXT NOT NULL,
            recurrence_type TEXT NOT NULL,
            recurrence_json TEXT NOT NULL,
            prochaine_echeance TEXT NOT NULL,
            actif INTEGER NOT NULL CHECK (actif IN (0, 1))
        );

        CREATE TABLE IF NOT EXISTS reglages (
            cle TEXT PRIMARY KEY,
            valeur TEXT NOT NULL
        );

        INSERT OR REPLACE INTO version_schema (id, version)
        VALUES (1, 1);
        "#,
    )?;
    Ok(())
}

pub fn appliquer_migrations(
    connection: &Connection,
    ancienne_version: i32,
) -> Result<(), ErreurApplication> {
    if ancienne_version == VERSION_COURANTE {
        return Ok(());
    }
    if ancienne_version > VERSION_COURANTE {
        return Err(ErreurApplication::BaseDeDonnees(
            "Le fichier de base de donnees provient d'une version plus recente".into(),
        ));
    }

    for migration in (ancienne_version + 1)..=VERSION_COURANTE {
        match migration {
            1 => creer_tables(connection)?,
            _ => {
                return Err(ErreurApplication::BaseDeDonnees(format!(
                    "Migration {migration} introuvable"
                )))
            }
        }
    }
    Ok(())
}
