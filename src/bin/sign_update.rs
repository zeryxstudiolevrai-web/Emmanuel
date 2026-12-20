use std::{env, error::Error, fs, path::PathBuf};

use base64::{engine::general_purpose::STANDARD, Engine};
use ed25519_dalek::{Signer, SigningKey};

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args_os().skip(1);
    let input = PathBuf::from(
        args.next()
            .ok_or("Usage: sign_update <input> <signature>")?,
    );
    let signature_path = PathBuf::from(
        args.next()
            .ok_or("Usage: sign_update <input> <signature>")?,
    );
    if args.next().is_some() {
        return Err("Usage: sign_update <input> <signature>".into());
    }

    let private_hex = env::var("UPDATE_SIGNING_KEY")?;
    let private_bytes = from_hex(private_hex.trim())?;
    let private_seed: [u8; 32] = private_bytes
        .try_into()
        .map_err(|_| "UPDATE_SIGNING_KEY must encode exactly 32 bytes")?;
    let key = SigningKey::from_bytes(&private_seed);
    let expected_public = from_hex(env::var("UPDATE_PUBLIC_KEY")?.trim())?;
    let expected_public: [u8; 32] = expected_public
        .try_into()
        .map_err(|_| "UPDATE_PUBLIC_KEY must encode exactly 32 bytes")?;
    if key.verifying_key().to_bytes() != expected_public {
        return Err("Signing key does not match UPDATE_PUBLIC_KEY".into());
    }
    let payload = fs::read(input)?;
    let signature = key.sign(&payload);
    fs::write(signature_path, STANDARD.encode(signature.to_bytes()))?;
    Ok(())
}

fn from_hex(value: &str) -> Result<Vec<u8>, Box<dyn Error>> {
    if value.len() % 2 != 0 {
        return Err("Hexadecimal value must have an even number of characters".into());
    }
    value
        .as_bytes()
        .chunks_exact(2)
        .map(|pair| {
            let pair = std::str::from_utf8(pair)?;
            Ok(u8::from_str_radix(pair, 16)?)
        })
        .collect()
}
