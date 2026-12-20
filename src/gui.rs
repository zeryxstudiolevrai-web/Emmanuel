use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, Sender},
        Arc,
    },
    thread,
};

use eframe::egui;
use rusqlite::Connection;

use crate::{
    config::{self, Reglages},
    db,
    editions::{self, Edition},
    erreur::ErreurApplication,
    updater::{self, EvenementMiseAJour, InfoVersion},
};

pub struct EmmanuelApp {
    connection: Option<Connection>,
    settings: Option<Reglages>,
    edition_configured: bool,
    selected_edition: Edition,
    update_enabled: bool,
    update_active: Arc<AtomicBool>,
    update_receiver: Receiver<EvenementMiseAJour>,
    install_sender: Sender<Result<String, String>>,
    install_receiver: Receiver<Result<String, String>>,
    available_update: Option<InfoVersion>,
    install_in_progress: bool,
    status: String,
    fatal_error: Option<String>,
    close_after_update: bool,
}

impl EmmanuelApp {
    pub fn new() -> Self {
        let update_active = Arc::new(AtomicBool::new(false));
        let update_receiver = updater::demarrer_surveillance(Arc::clone(&update_active));
        let (install_sender, install_receiver) = mpsc::channel();
        let mut app = Self {
            connection: None,
            settings: None,
            edition_configured: false,
            selected_edition: Edition::Protestante,
            update_enabled: true,
            update_active,
            update_receiver,
            install_sender,
            install_receiver,
            available_update: None,
            install_in_progress: false,
            status: "Initialisation...".into(),
            fatal_error: None,
            close_after_update: false,
        };
        app.initialize();
        app
    }

    fn initialize(&mut self) {
        match Self::open_database() {
            Ok(connection) => {
                self.connection = Some(connection);
                if let Err(error) = self.load_settings() {
                    self.fail(error);
                    return;
                }
                if let Err(error) = self.start_reminder_scheduler() {
                    self.fail(error);
                    return;
                }
                if self.edition_configured {
                    if let Err(error) = self.import_local_bibles() {
                        self.fail(error);
                        return;
                    }
                }
                self.status = format!("Base locale : {}", db::chemin_base_de_donnees().display());
            }
            Err(error) => self.fail(error),
        }
    }

    fn open_database() -> Result<Connection, ErreurApplication> {
        let connection = db::obtenir_connexion()?;
        db::initialiser_si_besoin(&connection)?;
        Ok(connection)
    }

    fn load_settings(&mut self) -> Result<(), ErreurApplication> {
        let connection = self.connection.as_ref().expect("Base deja initialisee");
        let settings = config::charger_reglages(connection)?;
        self.edition_configured = editions::edition_est_configuree(connection)?;
        self.selected_edition = settings.edition;
        self.update_enabled = settings.verifier_mises_a_jour;
        self.update_active
            .store(self.update_enabled, Ordering::Relaxed);
        self.settings = Some(settings);
        Ok(())
    }

    fn start_reminder_scheduler(&self) -> Result<(), ErreurApplication> {
        let connection = db::obtenir_connexion()?;
        crate::reminders::planificateur::demarrer_planificateur(connection);
        Ok(())
    }

    fn import_local_bibles(&mut self) -> Result<(), ErreurApplication> {
        let connection = self.connection.as_ref().expect("Base deja initialisee");
        let source_roots = [
            std::env::current_exe()?
                .parent()
                .map(|path| path.join("data")),
            std::env::current_dir().ok().map(|path| path.join("data")),
        ];
        let mut imported = Vec::new();
        for edition in ["catholique", "protestante", "orthodoxe"] {
            let source = source_roots
                .iter()
                .flatten()
                .map(|root| root.join(format!("{edition}.json")))
                .find(|path| path.exists());
            if let Some(source) = source {
                let was_imported =
                    crate::bible::import::importer_si_necessaire(connection, edition, &source)?;
                if was_imported {
                    imported.push(edition);
                }
            }
        }
        if !imported.is_empty() {
            self.status = format!("Editions importees : {}", imported.join(", "));
        }
        Ok(())
    }

    fn select_edition(&mut self, edition: Edition) {
        let Some(connection) = self.connection.as_ref() else {
            return;
        };
        match editions::configurer_edition(connection, edition) {
            Ok(()) => {
                self.selected_edition = edition;
                self.edition_configured = true;
                if let Some(settings) = self.settings.as_mut() {
                    settings.edition = edition;
                }
                match self.import_local_bibles() {
                    Ok(()) => self.status = format!("Edition active : {}", edition.label()),
                    Err(error) => self.fail(error),
                }
            }
            Err(error) => self.fail(error),
        }
    }

    fn set_updates_enabled(&mut self, enabled: bool) {
        let Some(connection) = self.connection.as_ref() else {
            return;
        };
        let Some(settings) = self.settings.as_mut() else {
            return;
        };
        settings.verifier_mises_a_jour = enabled;
        match config::sauvegarder_reglages(connection, settings) {
            Ok(()) => {
                self.update_enabled = enabled;
                self.update_active.store(enabled, Ordering::Relaxed);
                self.status = if enabled {
                    "Verification des mises a jour active (toutes les 10 minutes)".into()
                } else {
                    "Verification des mises a jour desactivee".into()
                };
            }
            Err(error) => self.fail(error),
        }
    }

    fn install_update(&mut self, info: InfoVersion) {
        if self.install_in_progress {
            return;
        }
        self.install_in_progress = true;
        self.status = format!("Telechargement de la version {}...", info.version);
        let sender = self.install_sender.clone();
        let backup_dir = db::chemin_base_de_donnees()
            .parent()
            .map(|path| path.join("backups"));
        thread::spawn(move || {
            let result = backup_dir
                .ok_or_else(|| "Dossier de sauvegarde introuvable".to_owned())
                .and_then(|path| {
                    updater::installer_mise_a_jour(&info, &path)
                        .map(|backup| backup.display().to_string())
                        .map_err(|error| error.to_string())
                });
            let _ = sender.send(result);
        });
    }

    fn fail(&mut self, error: impl std::fmt::Display) {
        let message = error.to_string();
        self.status = message.clone();
        self.fatal_error = Some(message);
    }

    fn receive_events(&mut self) {
        while let Ok(event) = self.update_receiver.try_recv() {
            match event {
                EvenementMiseAJour::Disponible(info) => {
                    self.status = format!("Version {} disponible", info.version);
                    self.available_update = Some(info);
                }
                EvenementMiseAJour::Aucune => {
                    if self.available_update.is_none() {
                        self.status = "Le logiciel est a jour".into();
                    }
                }
                EvenementMiseAJour::Desactivee => {
                    self.status = "Mises a jour inactives : cle de signature non configuree".into();
                }
                EvenementMiseAJour::Erreur(error) => {
                    self.status = format!("Verification impossible : {error}");
                }
            }
        }

        while let Ok(result) = self.install_receiver.try_recv() {
            self.install_in_progress = false;
            match result {
                Ok(backup) => {
                    self.status =
                        format!("Mise a jour prete. Redemarrage en cours. Sauvegarde : {backup}");
                    self.available_update = None;
                    self.close_after_update = true;
                }
                Err(error) => self.status = format!("Installation impossible : {error}"),
            }
        }
    }

    fn draw_update_dialog(&mut self, context: &egui::Context) {
        let Some(info) = self.available_update.clone() else {
            return;
        };
        let mut open = true;
        egui::Window::new("Mise a jour disponible")
            .collapsible(false)
            .resizable(true)
            .open(&mut open)
            .show(context, |ui| {
                ui.label(format!("Version {} disponible", info.version));
                if !info.notes.is_empty() {
                    ui.separator();
                    ui.label(&info.notes);
                }
                ui.separator();
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(!self.install_in_progress, egui::Button::new("Installer"))
                        .clicked()
                    {
                        self.install_update(info.clone());
                    }
                    if ui
                        .add_enabled(!self.install_in_progress, egui::Button::new("Plus tard"))
                        .clicked()
                    {
                        self.available_update = None;
                        self.status = "Mise a jour reportee".into();
                    }
                });
            });
        if !open && !self.install_in_progress {
            self.available_update = None;
        }
    }
}

impl Default for EmmanuelApp {
    fn default() -> Self {
        Self::new()
    }
}

impl eframe::App for EmmanuelApp {
    fn update(&mut self, context: &egui::Context, _frame: &mut eframe::Frame) {
        self.receive_events();
        if self.close_after_update {
            context.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }

        egui::CentralPanel::default().show(context, |ui| {
            ui.heading("Emmanuel");
            ui.label("Application d'etude biblique hors ligne");
            ui.separator();

            if let Some(error) = &self.fatal_error {
                ui.colored_label(egui::Color32::RED, error);
            } else if !self.edition_configured {
                ui.label("Choisis l'edition a utiliser :");
                egui::ComboBox::from_label("Edition")
                    .selected_text(self.selected_edition.label())
                    .show_ui(ui, |ui| {
                        for edition in [
                            Edition::Catholique,
                            Edition::Protestante,
                            Edition::Orthodoxe,
                        ] {
                            if ui
                                .selectable_value(
                                    &mut self.selected_edition,
                                    edition,
                                    edition.label(),
                                )
                                .clicked()
                            {
                                self.select_edition(edition);
                            }
                        }
                    });
            } else {
                ui.label(format!(
                    "Edition active : {}",
                    self.selected_edition.label()
                ));
            }

            ui.separator();
            let mut enabled = self.update_enabled;
            if ui
                .checkbox(
                    &mut enabled,
                    "Verifier les mises a jour toutes les 10 minutes",
                )
                .changed()
            {
                self.set_updates_enabled(enabled);
            }
            ui.label(&self.status);
            ui.add_space(12.0);
            ui.label("La fenetre peut rester reduite. La fermer arrete les verifications.");
            ui.label(
                "Les verifications contactent GitHub; elles n'envoient ni Bible ni donnees personnelles de l'application.",
            );
        });

        self.draw_update_dialog(context);
        context.request_repaint_after(std::time::Duration::from_millis(250));
    }
}
