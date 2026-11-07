//! Cola local de envíos. El XML firmado se guarda UNA vez (bytes exactos + SHA-256).
//! Un reintento tras timeout reenvía EXACTAMENTE los mismos bytes: nunca se reconstruye ni se refirma,
//! porque la DGII pudo haber recibido el primero (mismo e-NCF + código de seguridad).
use sha2::{Digest, Sha256};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Estado { Pendiente, Enviado { track_id: String }, Aceptado, Rechazado(String), ErrorRed }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Envio { pub encf: String, signed_xml: Vec<u8>, sha256: String, pub intentos: u32, pub estado: Estado }

impl Envio {
    pub fn new(encf: String, signed_xml: Vec<u8>) -> Self {
        let sha256 = hex(&Sha256::digest(&signed_xml));
        Self { encf, signed_xml, sha256, intentos: 0, estado: Estado::Pendiente }
    }
    /// Bytes para (re)enviar; verifica integridad. No hay API para modificar el XML.
    pub fn bytes_for_send(&mut self) -> Result<&[u8], &'static str> {
        if hex(&Sha256::digest(&self.signed_xml)) != self.sha256 { return Err("XML firmado alterado"); }
        self.intentos += 1;
        Ok(&self.signed_xml)
    }
    pub fn sha256(&self) -> &str { &self.sha256 }
}

fn hex(b: &[u8]) -> String { b.iter().map(|x| format!("{x:02x}")).collect() }

#[cfg(test)]
mod t { use super::*;
    #[test] fn identical_retry() {
        let mut e = Envio::new("E310000000001".into(), b"<ECF>firmado</ECF>".to_vec());
        let a = e.bytes_for_send().unwrap().to_vec();
        e.estado = Estado::ErrorRed;
        let b = e.bytes_for_send().unwrap().to_vec();
        assert_eq!(a, b); assert_eq!(e.intentos, 2);
    }
}
