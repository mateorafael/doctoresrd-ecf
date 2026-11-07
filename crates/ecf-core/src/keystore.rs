//! Almacén cifrado LOCAL del .p12 y su contraseña (AES-256-GCM, llave derivada con Argon2id
//! a partir de un secreto guardado en el llavero del SO: Keychain en macOS, Credential Manager
//! en Windows). Este módulo no tiene NINGUNA función de red: nunca sube, sincroniza ni registra
//! el certificado. No existe firma remota.
use aes_gcm::{aead::{Aead, KeyInit}, Aes256Gcm, Nonce};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

#[derive(thiserror::Error, Debug)]
pub enum KsError { #[error("io")] Io(#[from] std::io::Error), #[error("cripto")] Crypto, #[error("formato")] Format }

#[derive(Serialize, Deserialize)]
struct Sealed { salt: Vec<u8>, nonce: Vec<u8>, ct: Vec<u8> }

#[derive(Serialize, Deserialize)]
pub struct CertBundle { pub p12: Vec<u8>, pub password: String }

impl std::fmt::Debug for CertBundle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("CertBundle(<redactado>)") }
}

fn key(master: &[u8], salt: &[u8]) -> Result<[u8; 32], KsError> {
    let mut k = [0u8; 32];
    argon2::Argon2::default().hash_password_into(master, salt, &mut k).map_err(|_| KsError::Crypto)?;
    Ok(k)
}

pub fn seal(path: &Path, master: &[u8], b: &CertBundle) -> Result<(), KsError> {
    let mut salt = [0u8; 16]; let mut nonce = [0u8; 12];
    rand::thread_rng().fill_bytes(&mut salt); rand::thread_rng().fill_bytes(&mut nonce);
    let c = Aes256Gcm::new_from_slice(&key(master, &salt)?).map_err(|_| KsError::Crypto)?;
    let pt = serde_json::to_vec(b).map_err(|_| KsError::Format)?;
    let ct = c.encrypt(Nonce::from_slice(&nonce), pt.as_ref()).map_err(|_| KsError::Crypto)?;
    fs::write(path, serde_json::to_vec(&Sealed { salt: salt.into(), nonce: nonce.into(), ct }).unwrap())?;
    Ok(())
}

pub fn open(path: &Path, master: &[u8]) -> Result<CertBundle, KsError> {
    let s: Sealed = serde_json::from_slice(&fs::read(path)?).map_err(|_| KsError::Format)?;
    let c = Aes256Gcm::new_from_slice(&key(master, &s.salt)?).map_err(|_| KsError::Crypto)?;
    let pt = c.decrypt(Nonce::from_slice(&s.nonce), s.ct.as_ref()).map_err(|_| KsError::Crypto)?;
    serde_json::from_slice(&pt).map_err(|_| KsError::Format)
}

#[cfg(test)]
mod t {
    use super::*;
    #[test] fn roundtrip_and_wrong_key() {
        let p = std::env::temp_dir().join("drd-ks-test.bin");
        seal(&p, b"master", &CertBundle { p12: vec![1, 2, 3], password: "x".into() }).unwrap();
        assert_eq!(open(&p, b"master").unwrap().p12, vec![1, 2, 3]);
        assert!(open(&p, b"otro").is_err());
        assert!(!format!("{:?}", open(&p, b"master").unwrap()).contains('x'));
    }
}
