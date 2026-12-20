use serde::{Deserialize, Serialize};

use crate::{db, erreur::ErreurApplication};

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Edition {
    Catholique,
    Protestante,
    Orthodoxe,
}

impl Edition {
    pub fn label(self) -> &'static str {
        match self {
            Self::Catholique => "Catholique",
            Self::Protestante => "Protestante",
            Self::Orthodoxe => "Orthodoxe",
        }
    }

    pub fn theme(self) -> (&'static str, &'static str) {
        match self {
            Self::Catholique => ("#6B2D5C", "#F7F1E8"),
            Self::Protestante => ("#2F5D50", "#F8F5ED"),
            Self::Orthodoxe => ("#8A5A44", "#F6F0E3"),
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Catholique => "catholique",
            Self::Protestante => "protestante",
            Self::Orthodoxe => "orthodoxe",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "catholique" => Some(Self::Catholique),
            "protestante" => Some(Self::Protestante),
            "orthodoxe" => Some(Self::Orthodoxe),
            _ => None,
        }
    }
}

pub fn edition_est_configuree(connection: &rusqlite::Connection) -> Result<bool, ErreurApplication> {
    Ok(db::lire_reglage(connection, "edition")?.is_some())
}

pub fn configurer_edition(
    connection: &rusqlite::Connection,
    edition: Edition,
) -> Result<(), ErreurApplication> {
    db::ecrire_reglage(connection, "edition", edition.key())
}
