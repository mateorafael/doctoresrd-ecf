//! Licencia DoctoresRD. Regla de pago (igual que drd-main billingState/isPubliclyListed):
//! PAGADO solo si subscriptionStatus == "active" y, si cancelAtPeriodEnd, endsAt > ahora.
//! "past_due", "canceled", "none", desconocido, error de red, timeout, JSON inválido => DENEGADO.
//! No hay desbloqueo offline permanente ni gracia offline para configurar/firmar/enviar.
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LicenseResponse {
    pub subscription_status: String,
    #[serde(default)] pub cancel_at_period_end: bool,
    #[serde(default)] pub ends_at_unix: Option<i64>,
    pub server_time_unix: i64,
    #[serde(default)] pub doctor_id: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision { Allowed, NotLoggedIn, NotPaid, Unverifiable }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action { OpenApp, Configure, SignAndSend, ExportIssued }

pub fn is_paid(r: &LicenseResponse) -> bool {
    if r.subscription_status != "active" { return false; }
    if r.cancel_at_period_end {
        return matches!(r.ends_at_unix, Some(t) if t > r.server_time_unix);
    }
    true
}

/// Resultado crudo de la verificación en línea (la hace la capa Tauri por HTTPS).
pub enum CheckResult { Ok(LicenseResponse), Unauthorized, NetworkError, BadResponse }

pub fn decide(logged_in: bool, check: &CheckResult) -> Decision {
    if !logged_in { return Decision::NotLoggedIn; }
    match check {
        CheckResult::Ok(r) if is_paid(r) => Decision::Allowed,
        CheckResult::Ok(_) => Decision::NotPaid,
        CheckResult::Unauthorized => Decision::NotLoggedIn,
        _ => Decision::Unverifiable, // fail-closed
    }
}

/// Qué se permite según la última decisión EN LÍNEA de esta sesión.
/// ExportIssued (exportar registros ya emitidos, local) se permite aun sin pago,
/// pero nunca configurar, firmar ni enviar.
pub fn permits(d: Decision, a: Action) -> bool {
    match a {
        Action::ExportIssued => true,
        _ => d == Decision::Allowed,
    }
}

#[cfg(test)]
mod t {
    use super::*;
    fn r(s: &str, c: bool, e: Option<i64>) -> LicenseResponse {
        LicenseResponse { subscription_status: s.into(), cancel_at_period_end: c, ends_at_unix: e, server_time_unix: 100, doctor_id: None }
    }
    #[test] fn paid_rule() {
        assert!(is_paid(&r("active", false, None)));
        assert!(is_paid(&r("active", true, Some(200))));
        assert!(!is_paid(&r("active", true, Some(50))));
        assert!(!is_paid(&r("active", true, None)));
        for s in ["past_due", "canceled", "none", "trial", ""] { assert!(!is_paid(&r(s, false, None))); }
    }
    #[test] fn fail_closed() {
        assert_eq!(decide(true, &CheckResult::NetworkError), Decision::Unverifiable);
        assert_eq!(decide(true, &CheckResult::BadResponse), Decision::Unverifiable);
        assert_eq!(decide(false, &CheckResult::Ok(r("active", false, None))), Decision::NotLoggedIn);
        assert!(!permits(Decision::Unverifiable, Action::SignAndSend));
        assert!(!permits(Decision::NotPaid, Action::Configure));
        assert!(permits(Decision::NotPaid, Action::ExportIssued));
    }
}
