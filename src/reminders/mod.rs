pub mod planificateur;

use chrono::{DateTime, Datelike, NaiveTime, Utc, Weekday};
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};

use crate::erreur::ErreurApplication;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub enum Recurrence {
    Ponctuel { date: DateTime<Utc> },
    Quotidien { heure: NaiveTime },
    Hebdomadaire { jour: Weekday, heure: NaiveTime },
}

#[derive(Clone, Debug)]
pub struct Rappel {
    pub id: i64,
    pub titre: String,
    pub message: String,
    pub recurrence: Recurrence,
    pub prochaine_echeance: DateTime<Utc>,
    pub actif: bool,
}

pub fn premiere_echeance(recurrence: &Recurrence) -> DateTime<Utc> {
    match recurrence {
        Recurrence::Ponctuel { date } => *date,
        Recurrence::Quotidien { heure } => prochaine_heure_quotidienne(*heure),
        Recurrence::Hebdomadaire { jour, heure } => prochaine_heure_hebdomadaire(*jour, *heure),
    }
}

fn prochaine_heure_quotidienne(heure: NaiveTime) -> DateTime<Utc> {
    let now = Utc::now();
    let candidate = now.date_naive().and_time(heure).and_utc();
    if candidate > now {
        candidate
    } else {
        candidate + chrono::Duration::days(1)
    }
}

fn prochaine_heure_hebdomadaire(jour: Weekday, heure: NaiveTime) -> DateTime<Utc> {
    let now = Utc::now();
    let mut candidate = now.date_naive().and_time(heure).and_utc();
    while candidate.weekday() != jour || candidate <= now {
        candidate = candidate + chrono::Duration::days(1);
    }
    candidate
}

pub fn creer_rappel(
    connection: &Connection,
    titre: &str,
    message: &str,
    recurrence: &Recurrence,
) -> Result<i64, ErreurApplication> {
    let echeance = premiere_echeance(recurrence);
    let recurrence_json = serde_json::to_string(recurrence)?;
    connection.execute(
        "INSERT INTO rappels
         (titre, message, recurrence_type, recurrence_json, prochaine_echeance, actif)
         VALUES (?1,?2,?3,?4,?5,1)",
        params![
            titre,
            message,
            recurrence_type(recurrence),
            recurrence_json,
            echeance.to_rfc3339()
        ],
    )?;
    Ok(connection.last_insert_rowid())
}

fn recurrence_type(recurrence: &Recurrence) -> &'static str {
    match recurrence {
        Recurrence::Ponctuel { .. } => "ponctuel",
        Recurrence::Quotidien { .. } => "quotidien",
        Recurrence::Hebdomadaire { .. } => "hebdomadaire",
    }
}
