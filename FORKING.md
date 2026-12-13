# Ekovoz Continuity & Independent Forking Guide / Guía de Continuidad y Bifurcación

> **Goal / Propósito:** Ensure any church, translator, developer, or community can clone **Ekovoz Engine**, compile everything from scratch, generate their own cryptographic signing identity, and publish their own verified Bibles and portals — **100% independently**, even if the original upstream account or portal ever goes offline.

---

## 1. Quickstart: Clone & Build from Scratch

### Prerequisites
- **Rust** (stable toolchain, e.g. via `rustup`)
- **Node.js >= 20** (for web tests and dev server; zero npm dependencies required)
- **Git**

### Clone & Verify
```bash
git clone https://github.com/ekovoz/ekovoz-engine.git
cd ekovoz-engine

# Verify Rust workspace builds cleanly (use -j 1 on 8 GB RAM machines)
cargo check --workspace

# Run web & worker tests
node --test workers/inbox-relay/test/index.test.mjs
```

Start the local web storefront:
```bash
node scripts/dev_server.mjs
```

---

## 2. Cryptographic Sovereignty: Generating Your Own Ed25519 Key

For security, the upstream release private seed is **never** stored in Git. Only its public key is pinned in the repository so users can verify official `.ekpack` archives.

When you fork Ekovoz to publish your own editions or languages, generate your own deterministic Ed25519 signing seed (`32` bytes = `64` hex chars):

### Step 2.1 — Generate a 32-byte Ed25519 seed (offline)
```bash
node -e '
const crypto = require("crypto");
const seed = crypto.randomBytes(32);
const pkcs8Prefix = Buffer.from("302e020100300506032b657004220420", "hex");
const priv = crypto.createPrivateKey({ key: Buffer.concat([pkcs8Prefix, seed]), format: "der", type: "pkcs8" });
const pubDer = crypto.createPublicKey(priv).export({ format: "der", type: "spki" });
const pub = pubDer.subarray(pubDer.length - 32);
console.log("PRIVATE_SEED_HEX (KEEP SECRET):", seed.toString("hex"));
console.log("PUBLIC_KEY_HEX:  ", pub.toString("hex"));
console.log("PUBLIC_KEY_BYTES:", Array.from(pub).map(b => "0x" + b.toString(16).padStart(2, "0")).join(", "));
'
```

Store **only the private seed** outside the repository:
- Either in `~/.ekovoz/sovereign_release_ed25519.seed`
- Or via environment variable `EKOVOZ_SIGNING_SEED_HEX=<64-hex-chars>` (or `EKOVOZ_SIGNING_KEY_FILE=/path/to/seed`).

> For local sandbox testing without a release key, set `EKOVOZ_ALLOW_EPHEMERAL_DEV_SIGNING=1`.

### Step 2.2 — Pin your own Public Key in the 3 canonical files
Replace the upstream public key bytes/hex with your newly generated `PUBLIC_KEY_BYTES` and `PUBLIC_KEY_HEX` in:
1. `crates/editorial-core/src/pack/ekpack_header_manifest.rs`
   - `SOVEREIGN_EKPACK_V3_PUBLIC_KEY` (`[u8; 32]`)
   - `SOVEREIGN_EKPACK_V3_PUBLIC_KEY_HEX` (`&str`)
2. `web/mostrador/ed25519_field_math.js`
   - `SOVEREIGN_ED25519_PUBLIC_KEY_HEX`
3. `tests/web/tribunal_packs_crypto.test.mjs`
   - Update the expected hex assertion on `SOVEREIGN_ED25519_PUBLIC_KEY_HEX`

Rebuild the WASM/pack verifier if you modify the pinned public key, and re-run `cargo test` + `node --test`.

---

## 3. Compiling Your Own Bibles & `.ekpack` Archives

1. Inspect or add open-licensed Bible sources (`PD`, `CC0-1.0`, `CC-BY`, `CC-BY-SA-4.0`) in `obras/biblia/corpora_registry.toml`.
2. Hydrate / normalize corpora and run the 8-lock verification pipeline:
   ```bash
   cargo run -p ekovoz-cli -- --help
   cargo run -p ekovoz-cli -- compile --work felices --lang es --paper letter
   cargo run -p ekovoz-cli -- compile --work biblia --lang stp --paper letter
   ```
3. Rebuild web manifests and packs with `xtask`:
   ```bash
   cargo run -p xtask -- build-web
   ```

---

## 4. Publishing Your Independent Portal, Continuity & Permanent Backups

1. **Static Hosting (`$0/mo`, Zero Credit Card):** Host `web/` (plus compiled `dist/` PDFs and `packs/`) on a non-expiring organizational domain such as GitHub Pages (`<your-org>.github.io`) or Codeberg Pages supporting `Range` requests (`HTTP 206`). Avoid annual paid domains tied to personal credit cards so printed booklets never break due to domain expiration or drop-catching.
2. **Non-Expiring Automation:** When mirroring a private engineering repo to a public OSS repo, use a repository **SSH Deploy Key** (`OSS_MIRROR_DEPLOY_KEY`) instead of an expiring PAT so synchronization never silently stops on a fixed calendar date.
3. **Institutional Discoverability & Archiving (`$0` Forever):**
   - **Internet Archive (`archive.org`):** Use for permanent PDF storage/CDN (note: `opensource` community items serve `NOINDEX, NOFOLLOW`, so do not rely on Archive.org alone for Google/Bing search traffic).
   - **Zenodo (CERN):** Connect public releases of `ekovoz-engine` to Zenodo (`.zenodo.json` is included) to mint an immutable, Google-Scholar-indexed **DOI**.
   - **Wikimedia Commons + Wikidata + Software Heritage:** Publish CC0 coloring plates to Wikimedia Commons, submit the public repository URL to **Software Heritage** (`archive.softwareheritage.org`), and link the verified DOI/Commons records into **Wikidata** and `sameAs` JSON-LD.
   - **Search Engines:** Point `robots.txt` to `sitemap_index.xml` and run `xtask push-index` (IndexNow) + `xtask seo-audit` on deployments.
4. **Community Inbox Relay (Optional):** Deploy `workers/inbox-relay/` to Cloudflare Workers pointing `GITHUB_OWNER` and `GITHUB_REPO` in `workers/inbox-relay/wrangler.toml` to your own triage repo.

---

## 5. Licenses
- **Source code (`crates/`, `web/`, `workers/`, `scripts/`, `tests/`):** [MIT License](LICENSE-CODE)
- **Editorial content, plates, and translations (`obras/`):** [Creative Commons Attribution-ShareAlike 4.0 (CC-BY-SA-4.0)](LICENSE-CONTENT)
