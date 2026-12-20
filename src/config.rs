use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use crate::{db, editions::Edition, erreur::ErreurApplication};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Reglages {
    pub theme: String,
    pub taille_police: u16,
    pub verifier_mises_a_jour: bool,
    pub moteur_recherche: String,
    pub edition: Edition,
}

pub fn valeurs_par_defaut() -> Reglages {
    Reglages {
        theme: "clair".into(),
        taille_police: 18,
        verifier_mises_a_jour: true,
        moteur_recherche: "generaliste".into(),
        edition: Edition::Protestante,
    }
}

pub fn charger_reglages(connection: &Connection) -> Result<Reglages, ErreurApplication> {
    let defaults = valeurs_par_defaut();
    let theme = db::lire_reglage(connection, "theme")?.unwrap_or(defaults.theme);
    let taille_police = db::lire_reglage(connection, "taille_police")?
        .and_then(|value| value.parse().ok())
        .unwrap_or(defaults.taille_police);
    let verifier_mises_a_jour = db::lire_reglage(connection, "verifier_mises_a_jour")?
        .and_then(|value| value.parse().ok())
        .unwrap_or(defaults.verifier_mises_a_jour);
    let moteur_recherche =
        db::lire_reglage(connection, "moteur_recherche")?.unwrap_or(defaults.moteur_recherche);
    let edition = db::lire_reglage(connection, "edition")?
        .and_then(|value| Edition::parse(&value))
        .unwrap_or(defaults.edition);

    Ok(Reglages {
        theme,
        taille_police,
        verifier_mises_a_jour,
        moteur_recherche,
        edition,
    })
}

pub fn sauvegarder_reglages(
    connection: &Connection,
    settings: &Reglages,
) -> Result<(), ErreurApplication> {
    db::ecrire_reglage(connection, "theme", &settings.theme)?;
    db::ecrire_reglage(
        connection,
        "taille_police",
        &settings.taille_police.to_string(),
    )?;
    db::ecrire_reglage(
        connection,
        "verifier_mises_a_jour",
        &settings.verifier_mises_a_jour.to_string(),
    )?;
    db::ecrire_reglage(connection, "moteur_recherche", &settings.moteur_recherche)?;
    db::ecrire_reglage(connection, "edition", settings.edition.key())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;

    #[test]
    fn sauvegarde_et_charge_ledition() {
        let connection = Connection::open_in_memory().unwrap();
        crate::db::initialiser_si_besoin(&connection).unwrap();
        let mut settings = valeurs_par_defaut();
        settings.edition = Edition::Catholique;
        settings.taille_police = 22;
        settings.verifier_mises_a_jour = false;
        sauvegarder_reglages(&connection, &settings).unwrap();
        let loaded = charger_reglages(&connection).unwrap();
        assert_eq!(loaded.edition, Edition::Catholique);
        assert_eq!(loaded.taille_police, 22);
        assert!(!loaded.verifier_mises_a_jour);
    }
}
