//! Telemetría: solo eventos de una lista cerrada, sin campos libres.
//! Nunca lleva nombres de pacientes, contenido de facturas, XML, RNC del comprador, montos ni certificados.
use serde::Serialize;

#[derive(Debug, Clone, Copy, Serialize)]
pub enum Evento { AppAbierta, WizardPaso(u8), PruebaConexion { ok: bool }, EnvioResultado { ok: bool }, Crash }

#[derive(Serialize)]
pub struct Payload { pub version: &'static str, pub os: &'static str, pub evento: Evento }

pub fn payload(evento: Evento) -> Payload { Payload { version: env!("CARGO_PKG_VERSION"), os: std::env::consts::OS, evento } }
