#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Capa Tauri. Toda acción fiscal pasa por `require(Action)`, que REVALIDA EN LÍNEA
//! contra DoctoresRD (fail-closed). La licencia NO viaja con datos fiscales: el servidor
//! DoctoresRD solo recibe el token de sesión y responde el estado de suscripción.
mod license_client;

use ecf_core::{dgii::{self, Ambiente}, keystore, license::{self, Action, Decision}};
use std::{path::PathBuf, sync::Mutex};
use tauri::{Manager, State};

#[derive(Default)]
struct AppState { last: Mutex<Option<Decision>> }

fn data_dir(app: &tauri::AppHandle) -> PathBuf {
    let d = app.path().app_local_data_dir().expect("data dir"); // local, nunca carpeta sincronizada por nosotros
    std::fs::create_dir_all(&d).ok(); d
}

async fn require(st: &State<'_, AppState>, a: Action) -> Result<(), String> {
    let d = license_client::check_online().await; // siempre en línea; sin caché
    *st.last.lock().unwrap() = Some(d);
    if license::permits(d, a) { Ok(()) } else { Err(msg(d).into()) }
}

fn msg(d: Decision) -> &'static str { match d {
    Decision::Allowed => "ok",
    Decision::NotLoggedIn => "Debe iniciar sesión con su cuenta DoctoresRD.",
    Decision::NotPaid => "Su suscripción DoctoresRD no está activa. Renuévela en doctoresrd.com para continuar.",
    Decision::Unverifiable => "No pudimos verificar su suscripción (sin conexión o servidor no disponible). Por seguridad, la app queda bloqueada hasta verificarla.",
}}

#[tauri::command]
async fn login(email: String, password: String) -> Result<(), String> { license_client::login(&email, &password).await }

#[tauri::command]
fn logout() -> Result<(), String> { license_client::logout() }

/// Se llama al abrir y al reanudar (foco de ventana).
#[tauri::command]
async fn license_status(st: State<'_, AppState>) -> Result<String, String> {
    let d = license_client::check_online().await;
    *st.last.lock().unwrap() = Some(d);
    Ok(match d {
        Decision::Allowed => "Allowed".into(),
        Decision::NotLoggedIn => "NotLoggedIn".into(),
        Decision::NotPaid => "NotPaid".into(),
        Decision::Unverifiable => "Unverifiable".into(),
    })
}

#[tauri::command]
async fn save_certificate(app: tauri::AppHandle, st: State<'_, AppState>, p12_path: String, password: String) -> Result<(), String> {
    require(&st, Action::Configure).await?;
    let p12 = std::fs::read(&p12_path).map_err(|_| "No se pudo leer el archivo .p12")?;
    let master = license_client::local_master_key()?;
    keystore::seal(&data_dir(&app).join("cert.sealed"), &master, &keystore::CertBundle { p12, password })
        .map_err(|_| "No se pudo guardar el certificado".to_string())
}

/// Prueba de conexión: pide la semilla DIRECTO a la DGII.
#[tauri::command]
async fn test_connection(st: State<'_, AppState>, ambiente: Ambiente) -> Result<String, String> {
    require(&st, Action::Configure).await?;
    let url = ambiente.semilla();
    assert!(dgii::is_dgii_host(&url));
    let r = reqwest::get(&url).await.map_err(|e| format!("Sin conexión con la DGII: {e}"))?;
    let ok = r.status().is_success() && r.text().await.unwrap_or_default().contains("valor");
    Ok(if ok { "Conexión con la DGII correcta (semilla recibida).".into() } else { "La DGII respondió, pero sin semilla válida.".into() })
}

/// Exportar registros YA emitidos a un lugar elegido por el usuario (permitido aun sin pago).
#[tauri::command]
async fn export_issued(app: tauri::AppHandle, st: State<'_, AppState>, dest: String) -> Result<u32, String> {
    require(&st, Action::ExportIssued).await?;
    let src = data_dir(&app).join("emitidos");
    std::fs::create_dir_all(&src).ok();
    let mut n = 0;
    for e in std::fs::read_dir(&src).map_err(|e| e.to_string())?.flatten() {
        std::fs::copy(e.path(), PathBuf::from(&dest).join(e.file_name())).map_err(|e| e.to_string())?; n += 1;
    }
    Ok(n)
}

// Envío de e-CF (firma XMLDSig + POST a DGII) llega en el hito 2; cuando exista, debe
// llamar require(Action::SignAndSend) ANTES de firmar y otra vez antes de cada envío,
// y usar ecf_core::outbox::Envio para reintentos con bytes idénticos.

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![login, logout, license_status, save_certificate, test_connection, export_issued])
        .run(tauri::generate_context!())
        .expect("error al iniciar");
}
