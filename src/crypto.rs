use aes_gcm::{
    Aes256Gcm,
    aead::{Aead, Key, KeyInit},
};
use anyhow::anyhow;
use base64::prelude::*;
use sha2::{Digest, Sha256};

pub fn decrypt(cipher_text: &str, key: &str) -> anyhow::Result<String> {
    let cipher_data = BASE64_STANDARD.decode(cipher_text)?;

    let Some(nonce_data) = cipher_data.get(0..12) else {
        return Err(anyhow!("Encrypted data too small"));
    };

    let Some(data) = cipher_data.get(12..) else {
        return Err(anyhow!("Encrypted data too small"));
    };

    let cipher_key = format!("{}{}", cipher_data.len() - 28, key);
    let cipher_key: Key<Aes256Gcm> = Sha256::digest(cipher_key);
    let cipher = Aes256Gcm::new(&cipher_key);

    let plain_data = cipher.decrypt(&nonce_data.try_into()?, data)?;
    let plain_text = String::from_utf8(plain_data)?;

    Ok(plain_text)
}
