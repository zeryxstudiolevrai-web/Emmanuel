use std::path::Path;

use rusqlite::Connection;

use crate::{
    annotations::{exporter_annotations as exporter_annotations_impl, TypeAnnotation},
    bible::recherche,
    config::{sauvegarder_reglages, Reglages},
    erreur::ErreurApplication,
    reminders::{creer_rappel as creer_rappel_impl, Recurrence},
};

pub fn liste_des_livres(connection: &Connection) -> Result<Vec<String>, ErreurApplication> {
    recherche::liste_des_livres(connection)
}

pub fn versets_du_chapitre(
    connection: &Connection,
    edition: &str,
    livre: &str,
    chapitre: i32,
) -> Result<Vec<crate::bible::Verset>, ErreurApplication> {
    recherche::versets_du_chapitre(connection, edition, livre, chapitre)
}

pub fn rechercher(
    connection: &Connection,
    edition: &str,
    query: &str,
) -> Result<Vec<crate::bible::Verset>, ErreurApplication> {
    recherche::rechercher_mot_cle(connection, edition, query)
}

pub fn ajouter_annotation(
    connection: &Connection,
    edition: &str,
    livre_id: i64,
    chapitre: i32,
    verset: i32,
    annotation: &TypeAnnotation,
) -> Result<i64, ErreurApplication> {
    crate::annotations::ajouter_annotation(
        connection,
        edition,
        livre_id,
        chapitre,
        verset,
        annotation,
    )
}

pub fn exporter_annotations(connection: &Connection, destination: &Path) -> Result<(), ErreurApplication> {
    exporter_annotations_impl(connection, destination)
}

pub fn creer_rappel(
    connection: &Connection,
    titre: &str,
    message: &str,
    recurrence: &Recurrence,
) -> Result<i64, ErreurApplication> {
    creer_rappel_impl(connection, titre, message, recurrence)
}

pub fn lire_reglages(connection: &Connection) -> Result<Reglages, ErreurApplication> {
    crate::config::charger_reglages(connection)
}

pub fn modifier_reglages(connection: &Connection, settings: &Reglages) -> Result<(), ErreurApplication> {
    sauvegarder_reglages(connection, settings)
}
