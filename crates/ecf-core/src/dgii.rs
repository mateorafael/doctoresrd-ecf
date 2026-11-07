//! Endpoints DGII. La app habla DIRECTO con la DGII; ningún servidor DoctoresRD está en este camino.
//! Solo cliente saliente: semilla -> validacioncertificado -> envío -> consultaresultado.
//!
//! RECEPCIÓN / APROBACIÓN COMERCIAL / AUTENTICACIÓN DE TERCEROS: INTENCIONALMENTE NO IMPLEMENTADO.
//! No alojamos esas URL en nuestro dominio y NO hay relay estilo CajitaRD (Cloudflare).
//! Pendiente de un diseño que no use nuestra nube (ver README).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[allow(non_camel_case_types)]
pub enum Ambiente { TesteCF, CerteCF, eCF }

impl Ambiente {
    pub fn path(self) -> &'static str { match self { Self::TesteCF => "testecf", Self::CerteCF => "certecf", Self::eCF => "ecf" } }
    fn base(self, svc: &str) -> String { format!("https://{svc}.dgii.gov.do/{}", self.path()) }
    pub fn semilla(self) -> String { format!("{}/autenticacion/api/autenticacion/semilla", self.base("ecf")) }
    pub fn validar_semilla(self) -> String { format!("{}/autenticacion/api/autenticacion/validarsemilla", self.base("ecf")) }
    pub fn recepcion_ecf(self) -> String { format!("{}/recepcion/api/facturaselectronicas", self.base("ecf")) }
    pub fn consulta_resultado(self, track_id: &str) -> String {
        format!("{}/consultaresultado/api/consultas/estado?trackid={track_id}", self.base("ecf"))
    }
    /// Factura de Consumo < RD$250,000 (tipo 32): resumen RFCE.
    pub fn recepcion_fc(self) -> String { format!("{}/recepcionfc/api/recepcion/ecf", self.base("fc")) }
}

/// Garantía estructural: ningún endpoint apunta a doctoresrd.
pub fn is_dgii_host(url: &str) -> bool {
    url.starts_with("https://ecf.dgii.gov.do/") || url.starts_with("https://fc.dgii.gov.do/")
}

#[cfg(test)]
mod t { use super::*;
    #[test] fn only_dgii() { for a in [Ambiente::TesteCF, Ambiente::CerteCF, Ambiente::eCF] {
        for u in [a.semilla(), a.validar_semilla(), a.recepcion_ecf(), a.consulta_resultado("x"), a.recepcion_fc()] { assert!(is_dgii_host(&u), "{u}"); }
    }}
}
