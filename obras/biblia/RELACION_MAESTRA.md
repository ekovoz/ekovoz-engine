# Relación Maestra y Absoluta — Ekovoz Biblia V2 (`MASTER_CENSUS` · `@req[BIB-V2-23]`)

- **Constitución Soberana Activa:** [`obras/biblia/BIBLIA_V2.md`](BIBLIA_V2.md) (`ARB-EKOVOZ-01..121` · archivo histórico V1 congelado en [`obras/biblia/archivo/biblias_v1_rondas1_45.md`](archivo/biblias_v1_rondas1_45.md))
- **Arquitectura de Transporte, WASM y Tipografía V2L-F (`D1-V2..D8-V2` · `D1-V2LAP..D9-V2LF`):** Contenedor autónomo sellado `.ekpack` (`codec_id = 2`, `EV3\x01` `Ed25519` `RFC 8032` vía `sign_domain_separated` + `EKPACK-V3-MANIFEST` + `meta_zstd_sha256_hex`, `flags & 0x20` CJK, `book_epistemic_tiers` `17 B`), montaje Same-Origin `/packs/` (`60` `.ekpack`: `35` Biblias humanas completas [`2` `Tier 0` + `33` `Tier 1`] + `12` `Tier 2` + `13` porciones `Tier 3` + `34` fuentes `.ttf.zst` Zstd-22, `0` preflight CORS), bóveda `IndexedDB` `Blob.slice` + `SHA-256` Authenticate-then-Decompress dentro del WASM + `Ed25519` fail-closed en UI (`50,928 B = 44,058 B + 6,870 B <= 52,000 B`, `0` custom sections; worker lazy `ekovoz_typeset_worker.wasm` `1,704,416 B`), `StreamingPdfSession` `Identity-H` con ranura tri-script `/F1+/F2+/F4` en `05_interlineal_estudio` (`#[repr(C)]` `PDFS`, `EditionRenderSpec` `14+2` + Braille `40` + Nemeth, `<= 14 MB` techo WASM / `<= 8 MB` arena, `0` `WinAnsi`), matriz canónica de `15` columnas (`col15_translit` en `66/66` TSVs y `matrix_tier0.ekpack`), `ekovoz-mostrador-v62`, `<= 1,600 LOC/archivo`, lazo óptico `splitmix64 + ECOM`, oráculo real `hayro 300 DPI`, proyección XOR de `1` vista por capítulo y semirretículo `CascadePatchV2` (`L1 > L2 > L3` en vivo + `ekovoz-cli apply-cascade` `L1..L5`)
- **Lenguas Vivas Cubiertas (`ISO 639-3`):** `7164` en `380` Sub-Clústeres Filogenéticos (`12` Macro-Regiones) + `2` Lenguas Clásicas Testigo `Tier 0` disjuntas (`he`, `grc`)
- **Canon Invariante:** `66` Libros · `1189` Capítulos · `31102` Versículos · `80` Bloques Canónicos
- **Corpus Testigo `Tier 0` Disjuntos (`66/66` en Disco):** `he, grc` (`he` WLC AT + Franz Delitzsch NT; `grc` LXX Swete 1930 AT + SRGNT NT)
- **Corpus Bíblicos `Tier 1` (`66/66` Canónicos Humanos en Disco `obras/biblia/corpus/` + `31` `eBible`):** `es, en` (`es` Siglo XXI Doble-Ancla + RV1909 `Frame 67`, `en` KJV/WEB) + `31` `Tier 1` `eBible` (`33` `Tier 1` totales: `ar, zh-Hans, fr, pt, ru, hi, bn, ur, fa, id, tr, it, ja, ko, sw, de, ceb, tgl, vie, yor, hat, cek, haw, hlt, ilo, kos, srp, tha, ton, ukr, zh-Hant`)
- **Corpus `Tier 2` (`27/66` NT Humano + `39/66` Andamiaje de Taller Honesto):** `stp, hrv, pon, amo, hau, jid, ndg, reg, sbk, wbi, adn, asj` (`stp` O'dam Tepehuano del Sur: NT SIL 2016 verificado `U(v) = 0.02` + AT de lectura limpia sin marcadores inline y huecos trazados en `stp_attention_map.tsv`)
- **Corpus `Tier 3` (`< 66` Porciones Humanas Dominio Público en `packs/*.ekpack`):** `arp, bre, cha, bsj, nay, tsn, ulk, wro, bea, kky, abc, anh, aqk` (`arp` Arapaho San Lucas, `bre` Bretón 4 Evangelios, `cha` Chamorro Salmos + Evangelios + Hechos)
- **Contenedores Autónomos Publicados en Mostrador Web (`packs/*.ekpack`, `0` JSON crudos en `web/data/`):** `es.ekpack` (`Frame 67` `es-1909`), `en.ekpack`, `he.ekpack`, `grc.ekpack`, `stp.ekpack` (`Tier 2`), `31` ediciones abiertas `eBible/Door43` `Tier 1` (`35` Biblias completas + `12` `Tier 2`), `13` porciones `Tier 3` (`arp, bre, cha, bsj, nay, tsn, ulk, wro, bea, kky, abc, anh, aqk`) y `matrix_tier0.ekpack` (`15` descriptores `Tier 0`)
- **Estrategia Científica de 4 Tiers (`GOLD-608`):** `Tier 1` (`66/66` humanas verificadas), `Tier 2` (`27/66` NT humano + `39/66` Taller `VSO/SOV/SVO` honesto), `Tier 3A/3B` (porciones + puente diglósico), `Tier 4` (Andamiaje Interlineal Leipzig `GMIS` de 4 líneas + Escalera Submodular `CELF-250`)
- **Pureza de Formato (Independencia Total):** `0 Bytes de Audio` · `0 Bytes de JPG` · `0` `.eco.zst` · `0` `.delta.zst`
- **Parches Comunitarios `CRDT (.wal.jsonl)` Plegados:** `69`

## Plenitud por Tier en 3 Ejes Ortogonales (`D8-TIER` + `B08`)

| Tier | Activas | En Cola | Cuarentena | % Abierto (`0 -ND`) | % Planeta (`7,164`) | Familias | % Canon Humano | Graduables |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| `T0` | `2` | `0` | `0` | `100.00%` (`2/2`) | `100.00%` (`2/2`) | `1/266` (`0.4%`) | `100.00%` (62204/62204) | `0` |
| `T1` | `33` | `0` | `5` | `86.84%` (`33/38`) | `3.24%` (`33/1020`) | `10/266` (`3.8%`) | `100.00%` (1026366/1026366) | `0` |
| `T2` | `12` | `1` | `4` | `70.59%` (`12/17`) | `0.77%` (`12/1550`) | `6/266` (`2.3%`) | `32.18%` (120108/373224) | `0` |
| `T3` | `13` | `2` | `0` | `86.67%` (`13/15`) | `0.28%` (`13/4594`) | `9/266` (`3.4%`) | `9.95%` (40211/404326) | `0` |
| `T4` | `7106` | `0` | `0` | `0.00%` (`7106/0`) | `99.19%` (`7106/7164`) | `266/266` (`100.0%`) | `0.00%` (0/221010812) | `0` |

| Macro-Región | Nombre Geográfico | Lenguas Vivas | Sub-Clústeres |
| :--- | :--- | :---: | :---: |
| `R01` | Mesoamérica, Andes y Amazonía | `793` | `36` |
| `R02` | Norteamérica y Ártico | `219` | `32` |
| `R03` | Europa Occidental y Mediterráneo | `163` | `33` |
| `R04` | Europa Oriental y Eurasia Eslava | `110` | `30` |
| `R05` | Anatolia, Cáucaso y Asia Central | `61` | `32` |
| `R06` | Medio Oriente y Creciente Fértil | `108` | `31` |
| `R07` | África del Norte, Sahel y Cuerno de África | `366` | `32` |
| `R08` | África Subsahariana, Cuenca del Congo y Golfo de Guinea | `1811` | `31` |
| `R09` | Subcontinente Indio e Himalaya | `621` | `32` |
| `R10` | Asia Oriental y Meseta Altaica | `368` | `33` |
| `R11` | Sudeste Asiático Continental e Insular | `1219` | `33` |
| `R12` | Oceanía, Papúa y Pacífico Sur | `1325` | `30` |
