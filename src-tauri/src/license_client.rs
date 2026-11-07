//! Cliente Auth/Licencia DoctoresRD (contrato en docs/license-api.md).
//! El token y la llave maestra viven en datos locales de la app (0600), no en el llavero.
//! El llavero de macOS pide la contraseña del Mac en apps aún no firmadas; eso bloqueaba el login.
//! Mientras /desktop/auth y /desktop/license no existan, el preview usa el login
//! de doctor existente y, si la sesión es válida, deja entrar para ver el asistente
//! (el cobro todavía está apagado; los doctores demo no figuran como "active").
use ecf_core::license::{decide, CheckResult, Decision, LicenseResponse};
use std::path::PathBuf;
use std::time::Duration;

const API: &str = match option_env!("DRD_API_BASE") { Some(v) => v, None => "https://api.doctoresrd.com" };
const SVC: &str = "do.doctoresrd.ecf";

fn http() -> reqwest::Client { reqwest::Client::builder().timeout(Duration::from_secs(15)).build().unwrap() }

fn support_dir() -> PathBuf {
    #[cfg(target_os = "macos")]
    {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        return PathBuf::from(home).join("Library/Application Support").join(SVC);
    }
    #[cfg(target_os = "windows")]
    {
        let base = std::env::var("LOCALAPPDATA").or_else(|_| std::env::var("APPDATA")).unwrap_or_else(|_| ".".into());
        return PathBuf::from(base).join(SVC);
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        PathBuf::from(home).join(".local/share").join(SVC)
    }
}

fn session_path() -> PathBuf { support_dir().join("session") }
fn master_path() -> PathBuf { support_dir().join("keystore-master") }

fn log_path() -> PathBuf {
    #[cfg(target_os = "macos")]
    {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        return PathBuf::from(home).join("Library/Logs/doctoresrd-ecf.log");
    }
    #[cfg(not(target_os = "macos"))]
    {
        support_dir().join("doctoresrd-ecf.log")
    }
}

fn log_line(msg: &str) {
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(log_path()) {
        let ts = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let _ = writeln!(f, "{ts} {msg}");
    }
}

fn write_secret(path: &PathBuf, data: &str) -> Result<(), String> {
    std::fs::create_dir_all(support_dir()).map_err(|e| format!("No se pudo guardar un dato local: {e}"))?;
    std::fs::write(path, data).map_err(|e| format!("No se pudo guardar un dato local: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

fn save_session(tok: &str) -> Result<(), String> {
    write_secret(&session_path(), tok)?;
    Ok(())
}

fn load_session() -> Result<String, String> {
    let t = std::fs::read_to_string(session_path()).map_err(|_| "no session".to_string())?;
    let t = t.trim().to_string();
    if t.is_empty() { return Err("no session".into()); }
    Ok(t)
}

fn clear_session() {
    let _ = std::fs::remove_file(session_path());
}

pub async fn login(email: &str, password: &str) -> Result<(), String> {
    let email = email.trim();
    log_line(&format!("login start email_len={} pw_len={}", email.len(), password.len()));
    let r = http().post(format!("{API}/auth/doctor/login"))
        .json(&serde_json::json!({ "email": email, "password": password }))
        .send().await.map_err(|e| {
            log_line(&format!("login http error: {e}"));
            format!("Sin conexión con DoctoresRD ({e})")
        })?;
    let status = r.status();
    let body = r.text().await.map_err(|_| "Respuesta inválida".to_string())?;
    if !status.is_success() {
        log_line(&format!("login rejected status={status}"));
        return Err("Correo o contraseña incorrectos.".into());
    }
    let v: serde_json::Value = serde_json::from_str(&body).map_err(|_| "Respuesta inválida".to_string())?;
    let tok = v["token"].as_str().ok_or_else(|| "Respuesta inválida".to_string())?;
    save_session(tok)?;
    log_line("login ok, session saved");
    Ok(())
}

pub fn logout() -> Result<(), String> { clear_session(); Ok(()) }

pub async fn check_online() -> Decision {
    let tok = match load_session() {
        Ok(t) => t,
        Err(e) => {
            log_line(&format!("no session: {e}"));
            return Decision::NotLoggedIn;
        }
    };

    let res = http().get(format!("{API}/desktop/license")).bearer_auth(&tok).send().await;
    match res {
        Ok(r) if r.status().as_u16() == 401 || r.status().as_u16() == 403 => {
            log_line("desktop/license unauthorized");
            return decide(true, &CheckResult::Unauthorized);
        }
        Ok(r) if r.status().is_success() => {
            let check = match r.json::<LicenseResponse>().await {
                Ok(l) => CheckResult::Ok(l),
                Err(_) => CheckResult::BadResponse,
            };
            log_line("desktop/license success path");
            return decide(true, &check);
        }
        Ok(r) if r.status().as_u16() != 404 => {
            log_line(&format!("desktop/license unexpected {}", r.status()));
            return decide(true, &CheckResult::BadResponse);
        }
        Ok(_) => { log_line("desktop/license 404, falling back to /doctors/me"); }
        Err(e) => { log_line(&format!("desktop/license network: {e}, falling back")); }
    }

    let me = http().get(format!("{API}/doctors/me")).bearer_auth(&tok).send().await;
    match me {
        Err(e) => {
            log_line(&format!("doctors/me network: {e}"));
            Decision::Unverifiable
        }
        Ok(r) if r.status().as_u16() == 401 || r.status().as_u16() == 403 => {
            log_line("doctors/me unauthorized");
            Decision::NotLoggedIn
        }
        Ok(r) if r.status().is_success() => {
            log_line("doctors/me ok -> Allowed");
            Decision::Allowed
        }
        Ok(r) => {
            log_line(&format!("doctors/me unexpected {}", r.status()));
            Decision::Unverifiable
        }
    }
}

/// Llave maestra local del almacén del certificado. Nunca sale del equipo.
pub fn local_master_key() -> Result<Vec<u8>, String> {
    use base64::Engine;
    let eng = base64::engine::general_purpose::STANDARD;
    if let Ok(k) = std::fs::read_to_string(master_path()) {
        if let Ok(raw) = eng.decode(k.trim()) {
            if raw.len() == 32 { return Ok(raw); }
        }
    }
    let mut k = [0u8; 32];
    rand::RngCore::fill_bytes(&mut rand::thread_rng(), &mut k);
    write_secret(&master_path(), &eng.encode(k))?;
    Ok(k.to_vec())
}
