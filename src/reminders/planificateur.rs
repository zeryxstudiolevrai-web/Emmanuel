use chrono::{DateTime, Duration, Utc};
use notify_rust::Notification;
use rusqlite::Connection;

use crate::{
    erreur::ErreurApplication,
    reminders::{Recurrence, Rappel},
};

pub fn demarrer_planificateur(connection: rusqlite::Connection) {
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_secs(60));
        let _ = verifier_echeances(&connection);
    });
}

pub fn verifier_echeances(connection: &Connection) -> Result<Vec<Rappel>, ErreurApplication> {
    let now = Utc::now();
    let mut statement = connection.prepare(
        "SELECT id, titre, message, recurrence_type, recurrence_json,
                prochaine_echeance, actif
         FROM rappels WHERE actif = 1",
    )?;
    let rows = statement.query_map([], |row| {
        let recurrence_json: String = row.get(4)?;
        let recurrence: Recurrence = serde_json::from_str(&recurrence_json)
            .map_err(|error| rusqlite::Error::FromSqlConversionFailure(
                4,
                rusqlite::types::Type::Text,
                Box::new(error),
            ))?;
        let date_text: String = row.get(5)?;
        let date = DateTime::parse_from_rfc3339(&date_text)
            .map(|value| value.with_timezone(&Utc))
            .map_err(|error| rusqlite::Error::FromSqlConversionFailure(
                5,
                rusqlite::types::Type::Text,
                Box::new(error),
            ))?;
        Ok(Rappel {
            id: row.get(0)?,
            titre: row.get(1)?,
            message: row.get(2)?,
            recurrence,
            prochaine_echeance: date,
            actif: row.get(6)?,
        })
    })?;

    let mut due = Vec::new();
    for row in rows {
        let rappel = row?;
        if rappel.prochaine_echeance <= now {
            declencher_notification(&rappel)?;
            calculer_prochaine_echeance(connection, &rappel)?;
            due.push(rappel);
        }
    }
    Ok(due)
}

pub fn declencher_notification(rappel: &Rappel) -> Result<(), ErreurApplication> {
    Notification::new()
        .summary(&rappel.titre)
        .body(&rappel.message)
        .show()
        .map(|_| ())
        .map_err(|error| ErreurApplication::Generic(error.to_string()))
}

pub fn calculer_prochaine_echeance(
    connection: &Connection,
    rappel: &Rappel,
) -> Result<(), ErreurApplication> {
    match &rappel.recurrence {
        Recurrence::Ponctuel { .. } => {
            connection.execute("UPDATE rappels SET actif = 0 WHERE id = ?1", [rappel.id])?;
        }
        Recurrence::Quotidien { heure } => {
            let mut next = rappel.prochaine_echeance + Duration::days(1);
            next = next.date_naive().and_time(*heure).and_utc();
            connection.execute(
                "UPDATE rappels SET prochaine_echeance = ?1 WHERE id = ?2",
                rusqlite::params![next.to_rfc3339(), rappel.id],
            )?;
        }
        Recurrence::Hebdomadaire { jour, heure } => {
            let mut next = rappel.prochaine_echeance + Duration::days(7);
            next = next.date_naive().and_time(*heure).and_utc();
            let _ = jour;
            connection.execute(
                "UPDATE rappels SET prochaine_echeance = ?1 WHERE id = ?2",
                rusqlite::params![next.to_rfc3339(), rappel.id],
            )?;
        }
    }
    Ok(())
}
