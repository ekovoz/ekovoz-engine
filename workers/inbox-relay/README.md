# Ekovoz Sovereign Contact & Community Inbox Relay (`workers/inbox-relay`)

Zero-dependency Cloudflare Worker (`$0/mes`, 100k req/day free tier) that receives:
1. **`ekovoz-contact-v1`** (Modal discreto de contacto desde web, `/pdf/<slug>/` y Quine `file:///`)
2. **`ekovoz-batch-v1`** (Bandeja del Taller comunitario de traducción)
3. **`GET /health`** (Estado de preparación sin exponer secretos para `.github/workflows/health_probe.yml`)

## Arquitectura Modular (Kernel Zero-Network + Shell I/O)
- `src/pow_guard.js`: Kernel puro Zero-Network para micro-PoW `SHA-256` ligado al payload (`12` bits, ventana `±300 s`, fallback FIPS 180-4 sin cookies).
- `src/payload_contract.js`: Validación estricta de `ekovoz-contact-v1` (`<= 20 KB`) y `ekovoz-batch-v1`, allowlist de `6` hosts bíblicos (bloqueo de spam externo), sanitización anti-CRLF (`Composition Kills`), y formateadores `text/plain` puros (`0` HTML, `0` `reply_to`).
- `src/sinks.js`: Doble sumidero tolerante a fallos (`Resend REST API` ↔ `GitHub Issues` en `ekovoz/ekovoz-inbox` con fallback `[FALLBACK-EMAIL-QUOTA]` y `[FALLBACK-GITHUB-DOWN]`).
- `src/index.js`: Router CORS (`ALLOW_NULL_ORIGIN="true"` con **0** `Access-Control-Allow-Credentials`), binding nativo `INBOX_RATE_LIMITER` (`ratelimits`, `$0/mes`) + respaldo local, honeypot silencioso (`202`) y `dwell_ms >= 1500 ms`.

## Propiedades de Privacidad (Regla D8)
- `OPERATOR_EMAIL` vive únicamente en `wrangler secret` — nunca entra a Git, HTML, JS ni al mirror OSS.
- Nunca configura header `Reply-To` directo al remitente ni renderiza HTML entrante.
- Descarta IP (`CF-Connecting-IP`), `User-Agent` y `Referer` del cuerpo enviado/archivado.

## Activación Única del Operador
1. Crear el repositorio privado `ekovoz/ekovoz-inbox` en GitHub:
   ```powershell
   gh repo create ekovoz/ekovoz-inbox --private --description "Private Ekovoz inbox & community batches"
   ```
2. Crear:
   - API Key gratuita de **Resend** (`100 emails/día`, `3,000/mes` gratis; con `onboarding@resend.dev` hacia tu cuenta verificada no requiere dominio propio).
   - Fine-Grained GitHub PAT acotado estrictamente a `ekovoz/ekovoz-inbox` (`Issues: Read and write`).
3. Cargar secretos cifrados y desplegar desde `workers/inbox-relay`:
   ```powershell
   npx wrangler secret put RESEND_API_KEY
   npx wrangler secret put OPERATOR_EMAIL
   npx wrangler secret put GITHUB_TOKEN
   npx wrangler deploy
   ```
4. Verificar salud (`200 OK`) y fijar `EKOVOZ_INBOX_DEFAULT_ENDPOINT` en `web/mostrador/inbox_relay_transport.js` (asegurando que el subdominio `*.workers.dev` no contenga identificadores personales D8).

## Verificación Local Determinista
```powershell
node --test workers/inbox-relay/test/index.test.mjs
```
