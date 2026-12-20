use std::{
    env,
    error::Error,
    fs::{self, OpenOptions},
    io::Write,
    path::PathBuf,
};

use ed25519_dalek::SigningKey;
use rand::{rngs::OsRng, RngCore};

fn main() -> Result<(), Box<dyn Error>> {
    let output = env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(default_key_path);
    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent)?;
    }

    let mut secret_seed = [0_u8; 32];
    OsRng.fill_bytes(&mut secret_seed);
    let signing_key = SigningKey::from_bytes(&secret_seed);
    let public_key = signing_key.verifying_key().to_bytes();

    let mut private_file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&output)?;
    writeln!(private_file, "{}", to_hex(&secret_seed))?;

    println!("Cle publique (variable GitHub UPDATE_PUBLIC_KEY):");
    println!("{}", to_hex(&public_key));
    eprintln!(
        "Cle privee creee dans {}. Gardez-la hors du depot et copiez son contenu dans le secret GitHub UPDATE_SIGNING_KEY.",
        output.display()
    );
    Ok(())
}

fn default_key_path() -> PathBuf {
    directories::ProjectDirs::from("org", "Emmanuel", "Emmanuel")
        .expect("Impossible de determiner le dossier utilisateur")
        .data_local_dir()
        .join("update-signing-key.hex")
}

fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}
