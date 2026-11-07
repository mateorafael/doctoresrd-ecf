# Contrato de endpoints de licencia (DoctoresRD API) — pendiente de implementar en drd-main

No existen hoy en drd-main. El cliente (`src-tauri/src/license_client.rs`) ya los usa. Estos endpoints
**solo** manejan identidad y suscripción: nunca reciben XML, e-CF, certificados, datos de pacientes ni montos.

## POST /desktop/auth/login
Body: `{ "email": string, "password": string, "client": "ecf-desktop" }`
200: `{ "token": string, "expiresAt": ISO8601 }` (token corto, p. ej. 12 h; revocable) · 401: credenciales inválidas.

## GET /desktop/license   (Authorization: Bearer <token>)
200:
```json
{ "subscriptionStatus": "active|past_due|canceled|none",
  "cancelAtPeriodEnd": false, "endsAtUnix": 1767225600,
  "serverTimeUnix": 1762476000, "doctorId": "d_123" }
```
401/403: sesión inválida o revocada.

Regla de pago (servidor y cliente, igual que `billingState.ts` / `isPubliclyListed`):
**pagado = status == "active" y (no cancelAtPeriodEnd o endsAtUnix > serverTimeUnix)**.
`past_due` NO cuenta como pagado para la app (no hay periodo de gracia). En drd-main no se encontró
`AzulSubscription`; si existe un modelo Azul, el servidor debe derivar `subscriptionStatus` de él y
negar ante cualquier ambigüedad. Cualquier otra cosa (errores, timeouts, JSON raro) => el cliente niega.

Sin cobro por factura: el servidor no cuenta facturas ni recibe eventos por factura.
