//! Núcleo sin UI de DoctoresRD e-CF: licencia (fail-closed), almacén cifrado local
//! del certificado, cliente DGII directo y cola de envío con reintento idéntico.
pub mod license;
pub mod keystore;
pub mod dgii;
pub mod outbox;
pub mod telemetry;
pub mod ncf;
