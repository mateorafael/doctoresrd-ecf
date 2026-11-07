//! Tipos e-NCF del primer hito.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TipoEcf { E31, E32, E33, E34 }
impl TipoEcf {
    pub fn code(self) -> &'static str { match self { Self::E31 => "31", Self::E32 => "32", Self::E33 => "33", Self::E34 => "34" } }
    pub fn nombre(self) -> &'static str { match self {
        Self::E31 => "Factura de Crédito Fiscal Electrónica", Self::E32 => "Factura de Consumo Electrónica",
        Self::E33 => "Nota de Débito Electrónica", Self::E34 => "Nota de Crédito Electrónica" } }
}
/// e-NCF = "E" + tipo (2) + secuencia (10 dígitos).
pub fn format_encf(t: TipoEcf, seq: u64) -> Option<String> {
    (seq > 0 && seq <= 9_999_999_999).then(|| format!("E{}{:010}", t.code(), seq))
}
#[cfg(test)] mod t { use super::*; #[test] fn f() { assert_eq!(format_encf(TipoEcf::E31, 1).unwrap(), "E310000000001"); } }
