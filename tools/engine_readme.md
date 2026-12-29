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

## Dual-Anchor Public-Domain Modernization (Solving the Licensing Wall)

Many open-scripture projects face a hard choice: accept restrictive `-NC` / `-ND` publisher licenses, or rely on unanchored AI translation from scratch. `ekovoz-engine` demonstrates a third, verifiable precedent — applied in production to Spanish (**`Reina-Valera 1909` → `Español Siglo XXI`**):

1. **Start from a proven Public-Domain classic:** Use an established historical text with zero copyright restrictions (e.g., RV1909 in Spanish; the same pipeline applies to other PD classics such as Segond 1910, Luther 1912, Riveduta 1927, Kralická 1613, or Synodal 1876).
2. **Anchor modernization against the source languages:** Update only archaic wording and syntax against the included Hebrew/Greek matrix (`WLC + SRGNT`, 444k+ tokens) under **8 deterministic Rust locks** (cardinality, verse spans, quotation PDA, Strong's alignment, zero truncation, script coverage, imposition, and semantic roles).
3. **Keep the original classic auditable inside the same bundle:** In `es.ekpack`, the untouched `es-1909` text is packed in `Frame 67` alongside the modernized edition so any reader or reviewer can diff verse by verse and submit community refinements via GitHub (`apply-cascade`).
4. **Legally clean for printing & forks:** Because the base is Public Domain, downstream churches, printers, and developers can redistribute, adapt, and print without `-NC` or `-ND` friction.

### Adapting the Engine for Your Language

If your church, translation team, or open-source project would like to apply the Dual-Anchor pattern to another public-domain classic — or adapt a writing system, booklet imposition profile, or manifest workflow — please open a **GitHub Issue** on `ekovoz/ekovoz-engine`. We are glad to adjust the engine and pipeline to fit real community needs.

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

Dual-licensed with explicit per-pack upstream attribution:
- **Source code (`crates/`, `web/`, `workers/`, `scripts/`, `tests/`):** `MIT` (`LICENSE-CODE`).
- **Original Ekovoz editorial works & census metadata:** `CC0-1.0` / `CC-BY-SA-4.0` (`LICENSE-CONTENT`).
- **Bundled Bible translations (`.ekpack`):** Every active pack in `packs/packs_manifest.json` carries its exact upstream `spdxLicense`, verified `spdxProofUrl`, and publisher `copyrightNotice`. Automated fail-closed gates enforce **zero `-ND`**, **zero `-NC`**, and **zero `All Rights Reserved`** packs so physical printing, local copy shops, and downstream forks stay legally clear.
