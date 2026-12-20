use ed25519_dalek::{Signature, VerifyingKey};

pub fn cle_publique_integree() -> Option<[u8; 32]> {
    let value = option_env!("UPDATE_PUBLIC_KEY")?.trim();
    let bytes = decode_hex(value)?;
    bytes.try_into().ok()
}

pub fn verifier_signature(data: &[u8], signature_bytes: &[u8]) -> bool {
    let Some(public_bytes) = cle_publique_integree() else {
        return false;
    };
    verifier_avec_cle(data, signature_bytes, &public_bytes)
}

fn verifier_avec_cle(data: &[u8], signature_bytes: &[u8], public_bytes: &[u8; 32]) -> bool {
    let Ok(public_key) = VerifyingKey::from_bytes(public_bytes) else {
        return false;
    };
    let Ok(signature) = Signature::from_slice(signature_bytes) else {
        return false;
    };
    public_key.verify_strict(data, &signature).is_ok()
}

fn decode_hex(value: &str) -> Option<Vec<u8>> {
    if value.len() % 2 != 0 {
        return None;
    }
    value
        .as_bytes()
        .chunks_exact(2)
        .map(|pair| {
            let pair = std::str::from_utf8(pair).ok()?;
            u8::from_str_radix(pair, 16).ok()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    #[test]
    fn verifies_only_the_signed_payload() {
        let signing_key = SigningKey::from_bytes(&[7; 32]);
        let signature = signing_key.sign(b"trusted update");
        let public_key = signing_key.verifying_key().to_bytes();

        assert!(verifier_avec_cle(
            b"trusted update",
            &signature.to_bytes(),
            &public_key
        ));
        assert!(!verifier_avec_cle(
            b"tampered update",
            &signature.to_bytes(),
            &public_key
        ));
        assert!(!verifier_avec_cle(b"trusted update", &[0; 64], &public_key));
    }
}
