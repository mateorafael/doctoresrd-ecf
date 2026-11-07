# DoctoresRD · Facturación electrónica (escritorio) — Hito 1

Programa instalable (Rust + Tauri 2, UI en español) para que médicos y clínicas emitan e-CF **directo con la DGII**
desde su computadora. Un solo código para **macOS (.dmg / .app)** y **Windows (.exe NSIS / .msi)**.
No es app de Mac App Store ni Microsoft Store.

## Estructura
- `crates/ecf-core` — lógica pura y probada: licencia fail-closed, almacén cifrado del .p12, endpoints DGII,
  cola de envío con reintento idéntico, tipos e-NCF 31/32/33/34, telemetría cerrada.
- `src-tauri` — comandos Tauri (login, license_status, save_certificate, test_connection, export_issued).
- `ui` — asistente de 6 pasos (HTML/JS sin dependencias).
- `docs/license-api.md` — contrato de los endpoints de login/licencia que faltan en la API DoctoresRD.

## Ejecutar
```bash
cargo test                          # pruebas de ecf-core (corre en Linux)
cargo install tauri-cli --version '^2'
cd src-tauri && cargo tauri dev     # requiere WebView del SO (ver abajo)
# API de pruebas: DRD_API_BASE=http://localhost:4000 cargo tauri dev
```
En el box Linux solo se compiló/probó `ecf-core` (no hay webkit2gtk). La capa Tauri no se compiló aquí.

## Instaladores
- **macOS** (en una Mac, Xcode CLT): `cargo tauri build --bundles dmg,app` (universal: `--target universal-apple-darwin`).
  Distribución fuera de la App Store: firmar con "Developer ID Application" y **notarizar**
  (`APPLE_SIGNING_IDENTITY`, `APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID`). Para .pkg: `productbuild` sobre el .app.
- **Windows** (en Windows con MSVC + WebView2): `cargo tauri build --bundles nsis,msi`. Firmar con certificado
  Authenticode (`certificateThumbprint` en tauri.conf.json) para evitar SmartScreen.
- CI sugerido: GitHub Actions con `tauri-apps/tauri-action` en `macos-latest` y `windows-latest` (no creado; sin repo remoto).
- Falta: íconos (`cargo tauri icon logo.png`).

## Login y suscripción (fail-closed)
- Sin sesión DoctoresRD o sin suscripción pagada, la app no pasa de la pantalla de entrada.
- Pagado = `active` y (sin cancelación o `endsAt` futuro). `past_due`, `canceled`, `none`, errores, timeouts → **denegado**.
- Revalidación **en línea** al abrir, al reanudar (foco), en cada paso del asistente y antes de cada acción fiscal
  (`require(Action)` en Rust). Sin caché de "pagado", sin desbloqueo offline, sin gracia offline.
- Tras cerrar sesión / impago: asistente y nueva emisión bloqueados; **solo** exportar registros ya emitidos.
- Token en el llavero del SO (Keychain / Credential Manager).

## Restricciones de compliance (a)–(g)
- (a) La app llama directo a `ecf.dgii.gov.do` / `fc.dgii.gov.do` (prueba `only_dgii`). Servidores DoctoresRD fuera del camino.
- (b) .p12, contraseña y llave: solo locales, AES-256-GCM + Argon2id, llave maestra en el llavero del SO. Sin red, sin logs (`Debug` redactado), sin firma remota.
- (c) **No** se alojan URL de recepción/aprobación/autenticación. **No** hay relay estilo CajitaRD/Cloudflare.
- (d) XML emitidos solo en disco local; exportación con selector de carpeta del usuario. Sin copia en nuestra nube.
- (e) El billing web no se toca y no llama a la DGII.
- (f) Suscripción plana: no hay código de conteo/cobro por factura.
- (g) Telemetría = enum cerrado (versión, SO, evento, ok/no). Sin pacientes ni contenido de factura.
- Reintentos: `outbox::Envio` guarda los bytes firmados una vez + SHA-256 y reenvía exactamente los mismos.

## Intencionalmente NO construido
- Recepción de e-CF de terceros, aprobación comercial, URL públicas (bloqueado hasta un diseño sin nuestra nube).
- Relay/proxy en la nube, envío de e-CF desde servidor, subida/sincronización del certificado, archivo de XML en servidor.
- Firma XMLDSig, construcción de XML e-CF, envío real y consultaresultado → **Hito 2** (endpoints ya definidos en `dgii.rs`).
- Endpoints `/desktop/*` en la API (solo contrato). No se tocaron flags de producción, no hubo deploy, no se envió la consulta DGII.
