# ekovoz-engine

Offline, zero-network **Rust + WebAssembly** typesetting, imposition, and multi-script PDF engine built to print open-licensed Bible editions, Gospel reading booklets, and illustrated Beatitudes coloring books in **262+ languages** across **31 writing systems** — directly inside a browser or on low-memory hardware (`$0/mo`, zero trackers, zero server-side rendering).

Live portal: **https://ekovoz.github.io/** · PDF catalog: **https://ekovoz.github.io/pdf/** · Spanish print-first passages: **https://ekovoz.github.io/imprimir/es/**

## Why this exists

Most digital scripture sites require constant internet access, ship ads or analytics, and break when printing booklets in Arabic, Nastaliq, Devanagari, Myanmar, or right-to-left scripts. `ekovoz-engine` treats paper as a first-class target:

- **Tiny cold WASM runtime (`< 52 KB`):** `ekovoz-player-wasm` decodes compact Zstd-compressed `.ekpack` archives (`RFC 8878` + `FSST` + `Ed25519` frame verification) directly in the browser using `HTTP 206 Range` requests.
- **Shared Rust/WASM PDF composer (`StreamingPdfSession`):** The exact same Rust typesetting crate (`crates/editorial-typeset`) runs natively in `ekovoz-cli` and inside a Web Worker (`ekovoz_typeset_worker.wasm`), supporting **31 OpenType scripts** with `rustybuzz` shaping, `unicode-bidi`, subsetted TrueType embedding (`/Identity-H` + `/ToUnicode`), and direct JPEG `/DCTDecode` passthrough.
- **Physical booklet imposition:** Computes saddle-stitch duplex spreads (Letter and A4, LTR and RTL polarity) with paper-thickness creep compensation and Inglis 4-hole fold/punch guides.
- **Dual-mode colophon & forensic zero-trace printing (`ColophonMode`):**
  - `PublicShare` (default for open classroom editions): places a single clean return line on the back cover so printed copies and WhatsApp PDFs stay connected without ads or login walls.
  - `StealthZero` (field-safety mode): strips all branding, URLs, and identifying `/Info` metadata and is verified by a byte-level forensic audit across raw bytes, UTF-16BE hex strings, and decompressed `FlateDecode` streams (`0` occurrences of `ekovoz`, `github.io`, or `archive.org`).
- **Zero cookies, zero trackers, zero lock-in:** Runs statically from GitHub Pages with offline Service Worker caching.

## Architecture Overview

```text
crates/
  editorial-core/          Seekable .ekpack container, language & corpus invariants
  editorial-typeset/       Shaping, BiDi, imposition, StreamingPdfSession, ColophonMode
  ekovoz-player-wasm/      <52 KB no_std reader WASM + optional typeset-worker feature
  ekovoz-cli/              Native CLI for batch PDF generation & verification
  xtask/                   Build pipeline, SEO capsule emitter, SimHash64 uniqueness audit
web/                       Static SPA + offline print hubs (hard cap: 30,000,000 B)
```

## Quick Verification (Reproducible)

```bash
# Run core PDF colophon & stealth forensic unit tests
cargo test -j 1 -p editorial-typeset --lib colophon_policy::tests -- --test-threads=1

# Run WASM payload & decoder unit tests
cargo test -j 1 -p ekovoz-player-wasm --lib felices_pdf -- --test-threads=1

# Run web runtime contracts (Node 20+)
node --test tests/web/felices_runtime.test.mjs tests/web/colophon_and_deeplink.test.mjs
```

> On low-memory hosts (8 GB RAM), run Cargo commands with `-j 1 -- --test-threads=1`.

## Archival & Citation

- **Source preservation (Software Heritage):** https://archive.softwareheritage.org/browse/origin/directory/?origin_url=https://github.com/ekovoz/ekovoz-engine
- **DOIs (Zenodo):** `10.5281/zenodo.25166961` · `10.5281/zenodo.25166718` · `10.5281/zenodo.25166770`
- **Public PDF archive:** https://archive.org/details/ekovoz

## Licensing

Dual-licensed:
- Source code: see `LICENSE-CODE`.
- Open textual & visual content: see `LICENSE-CONTENT` and per-edition SPDX metadata (`CC0-1.0` / `CC-BY-SA-4.0` / Public Domain).
