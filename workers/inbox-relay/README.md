# Ekovoz Anonymous Community Inbox Relay (`workers/inbox-relay`)

Zero-dependency Cloudflare Worker (`$0/mes`, 100k req/day free tier) that receives anonymous `ekovoz-batch-v1` review batches from Ekovoz Web and forwards them as structured issues into the **private** repository `ekovoz/ekovoz-inbox`.

## Privacy & Security Properties
- No user login, email address, or Google reCAPTCHA required (accessible behind strict firewalls).
- Discards client IP, `User-Agent`, `Referer`, and country headers; zero payload logging.
- Ephemeral in-memory rate limit and silent honeypot (`website` field).
- Uses a least-privilege Fine-Grained GitHub PAT scoped **only** to `ekovoz/ekovoz-inbox` (`Issues: Read and write`).

## One-Time Operator Setup
1. Create private repository `ekovoz/ekovoz-inbox` on GitHub.
2. Create a Fine-Grained Personal Access Token limited to `ekovoz/ekovoz-inbox` with `Issues: Read and write` permission only.
3. Deploy from `workers/inbox-relay`:
   ```powershell
   npx wrangler secret put GITHUB_TOKEN
   npx wrangler deploy
   ```
4. Set `globalThis.__EKOVOZ_INBOX_ENDPOINT__` (or configure `WORKSHOP_INBOX_DEFAULT_ENDPOINT` in `web/mostrador/workshop_inbox_client.js`) to the deployed `https://<worker>.<subdomain>.workers.dev` URL.
5. Periodically download/triage batches from `ekovoz/ekovoz-inbox` and feed them into the central factory:
   ```powershell
   cargo run -p ekovoz-cli -- triage-inbox --lang es --input path/to/inbox_batches --apply
   ```

## Local Verification
```powershell
node --test workers/inbox-relay/test/index.test.mjs
```
