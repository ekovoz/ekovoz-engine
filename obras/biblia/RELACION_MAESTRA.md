# Relación Maestra y Absoluta — Ekovoz Biblia V2 (`MASTER_CENSUS` · `@req[BIB-V2-23]`)

- **Constitución Soberana Activa:** [`obras/biblia/BIBLIA_V2.md`](BIBLIA_V2.md) (`ARB-EKOVOZ-01..121` · archivo histórico V1 congelado en [`obras/biblia/archivo/biblias_v1_rondas1_45.md`](archivo/biblias_v1_rondas1_45.md))
- **Arquitectura de Transporte, WASM y Tipografía V2L-F (`D1-V2..D8-V2` · `D1-V2LAP..D9-V2LF`):** Contenedor autónomo sellado `.ekpack` (`codec_id = 2`, `EV3\x01` `Ed25519` `RFC 8032` vía `sign_domain_separated` + `EKPACK-V3-MANIFEST` + `meta_zstd_sha256_hex`, `flags & 0x20` CJK, `book_epistemic_tiers` `17 B`), montaje Same-Origin `/packs/` (`262` `.ekpack` en `packs/` [activos en `packs_manifest.json`]: `82` Biblias humanas completas [`2` `Tier 0` + `80` `Tier 1`] + `106` `Tier 2` + `74` porciones `Tier 3` + `34` fuentes `.ttf.zst` Zstd-22, `0` preflight CORS), bóveda `IndexedDB` `Blob.slice` + `SHA-256` Authenticate-then-Decompress dentro del WASM + `Ed25519` fail-closed en UI (`ekovoz_player_wasm.wasm` `43,591 B <= 52,000 B`, `0` custom sections, `qr_stream_receiver_wasm` archivado en crates; worker lazy `ekovoz_typeset_worker.wasm` `1,859,318 B < 2.0 MB`), `StreamingPdfSession` `Identity-H` con ranura tri-script `/F1+/F2+/F4` en `05_interlineal_estudio` (`#[repr(C)]` `PDFS`, `EditionRenderSpec` `14+2` + `17/18` + Braille `40` + Nemeth, `<= 14 MB` techo WASM / `<= 8 MB` arena, `0` `WinAnsi`), matriz canónica de `15` columnas (`col15_translit` en `66/66` TSVs y `matrix_tier0.ekpack`), `ekovoz-mostrador-v74`, `<= 1,600 LOC/archivo`, lazo óptico `splitmix64 + ECOM`, oráculo real `hayro 300 DPI`, proyección XOR de `1` vista por capítulo y semirretículo `CascadePatchV2` (`L1 > L2 > L3` en vivo + `ekovoz-cli apply-cascade` `L1..L5`)
- **Lenguas Vivas Cubiertas (`ISO 639-3`):** `7164` en `380` Sub-Clústeres Filogenéticos (`12` Macro-Regiones) + `2` Lenguas Clásicas Testigo `Tier 0` disjuntas (`he`, `grc`)
- **Canon Invariante:** `66` Libros · `1189` Capítulos · `31102` Versículos · `80` Bloques Canónicos
- **Corpus Testigo `Tier 0` Disjuntos (`66/66` en Disco):** `he, grc` (`he` WLC AT + Franz Delitzsch NT; `grc` LXX Swete 1930 AT + SRGNT NT)
- **Corpus Bíblicos `Tier 1` (`66/66` Canónicos Humanos en Disco `obras/biblia/corpus/` + `78` `eBible`):** `es, en` (`es` Siglo XXI Doble-Ancla + RV1909 `Frame 67`, `en` KJV/WEB) + `78` `Tier 1` `eBible` (`80` `Tier 1` totales: `ar, zh-Hans, fr, pt, ru, hi, bn, ur, fa, it, ja, ko, sw, de, ceb, nld, tgl, vie, yor, hat, cek, haw, hlt, ilo, kos, mya, npi, srp, tha, ton, ukr, hrv, hau, zh-Hant, asm, beo, ckb, cth, dwr, ewe, guj, hil, hne, ibo, kik, lin, lug, luo, mal, mar, nya, ory, pan, sna, tam, tel, twi, uig, kan, gax, gaz, kbq, mdy, mkw, msy, nde, shr, tcz, tdx, run, lao, ibb, bis, ach, nyn, drs, nme, rmc`)
- **Corpus `Tier 2` (`27/66` NT Humano + `39/66` Andamiaje de Taller Honesto):** `id, tr, stp, ces, pon, amo, dov, ndg, reg, sbk, wbi, tsn, adn, ahr, alw, asj, bdv, bfz, dhn, ena, bgc, bgg, bhd, bhi, bht, bhu, bkw, bwo, csy, cug, dao, dne, dnv, dso, ekk, fin, hun, mni, nob, pol, quc, slk, yao, vid, hoy, lbm, hre, lga, sav, zaj, row, yom, gaq, gbl, ghn, goj, gux, hlb, hwo, ikz, isn, iyx, jni, kdc, kff, kiz, klg, lag, ldb, lyn, mgh, mgv, mpa, mwe, nag, nit, nww, poy, rmn, sbs, sby, sce, sch, taw, tgj, thr, tvt, tyx, unx, utr, vaa, xnj, ydd, zak, zin, ztp, rhg, rmy, isl, kin, heb, mai, mag, kas, toi, efi` (`stp` O'dam Tepehuano del Sur: NT SIL 2016 verificado `U(v) = 0.02` + AT de lectura limpia sin marcadores inline y huecos trazados en `stp_attention_map.tsv`)
- **Corpus `Tier 3` (`< 66` Porciones Humanas Dominio Público en `packs/*.ekpack`):** `arp, bre, cha, bsj, nay, ulk, wro, bea, kky, asg, abc, anh, aqk, eka, bsw, bsp, bou, bvw, bwc, dji, lit, bpx, buj, mbu, yer, wlo, kfc, kxv, zga, peg, mfm, yaf, lth, rei, sur, nkn, omb, mgj, plj, gel, six, tap, gyz, wja, mfo, rup, wbq, glw, nce, pwr, tbx, tsw, kdl, pga, idc, stw, thd, puu, ymp, zbu, gdf, hav, hru, jum, xsn, cfm, khj, kqa, mey, mzq, njd, pdo, pub, yij` (`arp` Arapaho San Lucas, `bre` Bretón 4 Evangelios, `cha` Chamorro Salmos + Evangelios + Hechos)
- **Contenedores Autónomos Publicados en Mostrador Web (`packs/*.ekpack`, `0` JSON crudos en `web/data/`):** `es.ekpack` (`Frame 67` `es-1909`), `en.ekpack`, `he.ekpack`, `grc.ekpack`, `stp.ekpack` (`Tier 2`), `78` ediciones abiertas `eBible/Door43` `Tier 1` (`82` Biblias completas + `106` `Tier 2`), `74` porciones `Tier 3` (`arp, bre, cha, bsj, nay, ulk, wro, bea, kky, asg, abc, anh, aqk, eka, bsw, bsp, bou, bvw, bwc, dji, lit, bpx, buj, mbu, yer, wlo, kfc, kxv, zga, peg, mfm, yaf, lth, rei, sur, nkn, omb, mgj, plj, gel, six, tap, gyz, wja, mfo, rup, wbq, glw, nce, pwr, tbx, tsw, kdl, pga, idc, stw, thd, puu, ymp, zbu, gdf, hav, hru, jum, xsn, cfm, khj, kqa, mey, mzq, njd, pdo, pub, yij`) y `matrix_tier0.ekpack` (`15` descriptores `Tier 0`)
- **Estrategia Científica de 4 Tiers (`GOLD-608`):** `Tier 1` (`66/66` humanas verificadas), `Tier 2` (`27/66` NT humano + `39/66` Taller `VSO/SOV/SVO` honesto), `Tier 3A/3B` (porciones + puente diglósico), `Tier 4` (Andamiaje Interlineal Leipzig `GMIS` de 4 líneas + Escalera Submodular `CELF-250`)
- **Pureza de Formato (Independencia Total):** `0 Bytes de Audio` · `0 Bytes de JPG` · `0` `.eco.zst` · `0` `.delta.zst`
- **Parches Comunitarios `CRDT (.wal.jsonl)` Plegados:** `69`

## Plenitud por Tier en 3 Ejes Ortogonales + L1 (`D8-TIER` + `D3-HRV`)

| Tier | Activas | En Cola | Cuarentena | % Abierto (`0 -ND`) | % Planeta (`7,164`) | % Mundo L1 | Equiv. Canon (L1) | Familias | % Canon Humano | Graduables |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| `T0` | `2` | `0` | `0` | `100.00%` (`2/2`) | `100.00%` (`2/2`) | `0.00%` | `0.0M` | `1/266` (`0.4%`) | `100.00%` (62204/62204) | `0` |
| `T1` | `80` | `0` | `4` | `100.00%` (`80/80`) | `7.84%` (`80/1020`) | `53.94%` | `4399.9M` | `17/266` (`6.4%`) | `100.00%` (2488160/2488160) | `0` |
| `T2` | `106` | `0` | `14` | `81.54%` (`106/130`) | `6.84%` (`106/1550`) | `3.91%` | `126.1M` | `18/266` (`6.8%`) | `29.52%` (973237/3296812) | `0` |
| `T3` | `74` | `0` | `6` | `89.16%` (`74/83`) | `1.61%` (`74/4594`) | `0.08%` | `0.7M` | `17/266` (`6.4%`) | `17.52%` (403274/2301548) | `0` |
| `T4` | `6905` | `0` | `0` | `0.00%` (`6905/0`) | `96.38%` (`6905/7164`) | `42.08%` | `0.0M` | `266/266` (`100.0%`) | `0.00%` (0/214759310) | `0` |

### Cascada Poblacional HRV (`Equiv. Canon: 55.49%` · `4526.7M / 8157M L1`)

| Cubeta HRV | Hablantes L1 | % Mundo L1 | Lenguas |
| :--- | :---: | :---: | :---: |
| Cobertura Plena Tier 1 (66 libros) | `4399871500` | `53.94%` | `79` |
| Cobertura Parcial Activa (T2/T3) | `325022800` | `3.98%` | `180` |
| Cola Abierta Lista (0-ND) | `0` | `0.00%` | `0` |
| Atrapada en Cuarentena Tecnica Reparable | `1047000` | `0.01%` | `24` |
| Oferta >=1M L1 Pendiente de Auditoria copr.htm | `0` | `0.00%` | `0` |
| Barrera Legal -ND / Archaic / Sin Oferta Abierta Verificada | `1698550000` | `20.82%` | `127` |
| Resto <1M L1 + Frontera Oral T4 + Residuo Censal | `1732730700` | `21.24%` | `6754` |

**Top Cuellos Accionables HRV (`sqrt(L1) / cost_lane`):**
1. `jav` (`T1` · carril `legal_nd_or_no_open_supply` · costo `20.0` · `68.00M L1`): Bloque L1 >=5M sin edicion 0-ND en eBible/Door43 (barrera -ND o sin texto abierto)
2. `sun` (`T1` · carril `legal_nd_or_no_open_supply` · costo `20.0` · `39.00M L1`): Bloque L1 >=5M sin edicion 0-ND en eBible/Door43 (barrera -ND o sin texto abierto)
3. `amh` (`T1` · carril `legal_nd_or_no_open_supply` · costo `20.0` · `33.00M L1`): Bloque L1 >=5M sin edicion 0-ND en eBible/Door43 (barrera -ND o sin texto abierto)
4. `pnb` (`T1` · carril `legal_nd_or_no_open_supply` · costo `20.0` · `119.00M L1`): Bloque L1 >=5M sin edicion 0-ND en eBible/Door43 (barrera -ND o sin texto abierto)
5. `yue` (`T1` · carril `legal_nd_or_no_open_supply` · costo `20.0` · `86.00M L1`): Bloque L1 >=5M sin edicion 0-ND en eBible/Door43 (barrera -ND o sin texto abierto)
6. `wuu` (`T1` · carril `legal_nd_or_no_open_supply` · costo `20.0` · `83.00M L1`): Bloque L1 >=5M sin edicion 0-ND en eBible/Door43 (barrera -ND o sin texto abierto)
7. `pbt` (`T1` · carril `legal_nd_or_no_open_supply` · costo `20.0` · `20.00M L1`): Bloque L1 >=5M sin edicion 0-ND en eBible/Door43 (barrera -ND o sin texto abierto)
8. `zlm` (`T1` · carril `legal_nd_or_no_open_supply` · costo `20.0` · `20.00M L1`): Bloque L1 >=5M sin edicion 0-ND en eBible/Door43 (barrera -ND o sin texto abierto)
9. `arz` (`T1` · carril `legal_nd_or_no_open_supply` · costo `20.0` · `77.00M L1`): Bloque L1 >=5M sin edicion 0-ND en eBible/Door43 (barrera -ND o sin texto abierto)
10. `skr` (`T1` · carril `legal_nd_or_no_open_supply` · costo `20.0` · `17.00M L1`): Bloque L1 >=5M sin edicion 0-ND en eBible/Door43 (barrera -ND o sin texto abierto)

#### Siguientes Mejores Jugadas Ejecutables (`ROI` 3 Carriles · `HRV-4`)

| # | ISO | Tier | Carril | `ROI` | `P_cal` | `Cost` | L1 | País | Fuente / Motivo |
| :---: | :--- | :---: | :--- | :---: | :---: | :---: | :---: | :---: | :--- |
| 1 | `pol` | `T1` | `track2_synth_tier0` | `672.0` | `0.85` | `8.0` | `40.00M` | — | `tier0_synth_nt_anchored` · T1-S Sintética anclada a Tier 0 + NT humano existente · en revisión humana |
| 2 | `ron` | `T1` | `track2_synth_tier0` | `563.8` | `0.85` | `10.0` | `24.00M` | `+PAÍS` | `tier0_synth_pilot` · T1-S Sintética anclada a Tier 0 · en revisión humana |
| 3 | `khm` | `T1` | `track2_synth_tier0` | `517.0` | `0.85` | `10.0` | `17.00M` | `+PAÍS` | `tier0_synth_pilot` · T1-S Sintética anclada a Tier 0 · en revisión humana |
| 4 | `heb` | `T1` | `track2_synth_tier0` | `507.3` | `0.85` | `8.0` | `2.80M` | `+PAÍS` | `tier0_synth_nt_anchored` · T1-S Sintética anclada a Tier 0 + NT humano existente · en revisión humana |
| 5 | `ell` | `T1` | `track2_synth_tier0` | `488.3` | `0.85` | `10.0` | `13.00M` | `+PAÍS` | `tier0_synth_pilot` · T1-S Sintética anclada a Tier 0 · en revisión humana |
| 6 | `swe` | `T1` | `track2_synth_tier0` | `465.6` | `0.85` | `10.0` | `10.00M` | `+PAÍS` | `tier0_synth_pilot` · T1-S Sintética anclada a Tier 0 · en revisión humana |
| 7 | `bul` | `T1` | `track2_synth_tier0` | `449.8` | `0.85` | `10.0` | `8.00M` | `+PAÍS` | `tier0_synth_pilot` · T1-S Sintética anclada a Tier 0 · en revisión humana |
| 8 | `als` | `T1` | `track2_synth_tier0` | `436.7` | `0.85` | `10.0` | `6.40M` | `+PAÍS` | `tier0_synth_pilot` · T1-S Sintética anclada a Tier 0 · en revisión humana |
| 9 | `dan` | `T1` | `track2_synth_tier0` | `430.1` | `0.85` | `10.0` | `5.60M` | `+PAÍS` | `tier0_synth_pilot` · T1-S Sintética anclada a Tier 0 · en revisión humana |
| 10 | `kat` | `T1` | `track2_synth_tier0` | `413.8` | `0.85` | `10.0` | `3.70M` | `+PAÍS` | `tier0_synth_pilot` · T1-S Sintética anclada a Tier 0 · en revisión humana |
| 11 | `khk` | `T1` | `track2_synth_tier0` | `407.6` | `0.85` | `10.0` | `3.00M` | `+PAÍS` | `tier0_synth_pilot` · T1-S Sintética anclada a Tier 0 · en revisión humana |
| 12 | `slv` | `T1` | `track2_synth_tier0` | `403.2` | `0.85` | `10.0` | `2.50M` | `+PAÍS` | `tier0_synth_pilot` · T1-S Sintética anclada a Tier 0 · en revisión humana |
| 13 | `mkd` | `T1` | `track2_synth_tier0` | `396.9` | `0.85` | `10.0` | `1.80M` | `+PAÍS` | `tier0_synth_pilot` · T1-S Sintética anclada a Tier 0 · en revisión humana |
| 14 | `hun` | `T1` | `track2_synth_tier0` | `383.1` | `0.85` | `8.0` | `13.00M` | — | `tier0_synth_nt_anchored` · T1-S Sintética anclada a Tier 0 + NT humano existente · en revisión humana |
| 15 | `ces` | `T1` | `track2_synth_tier0` | `352.4` | `0.85` | `8.0` | `11.00M` | — | `tier0_synth_nt_anchored` · T1-S Sintética anclada a Tier 0 + NT humano existente · en revisión humana |

### Arca de Noé por País (`200 Países/Territorios ISO 3166-1` · `T1 L1 #1: 100/200 [50.00%]` · `T1 Co-Nac: 32/200` · `Activa T1–T3: 146/200 [73.00%]`)

| Estado País | Países | % Países | Población | % Mundo |
| :--- | :---: | :---: | :---: | :---: |
| Cobertura Plena Nativa L1 #1 (T1 66/66 en lengua mayoritaria) | `100` | `50.00%` | `6253813000` | `76.67%` |
| Cobertura T1 Co-Nacional (otra lengua nacional T1; falta L1 #1) | `32` | `16.00%` | `873346000` | `10.71%` |
| Cobertura Parcial Nativa T2/T3 (NT / porciones) | `14` | `7.00%` | `469363000` | `5.75%` |
| Solo Puente Vehicular Oficial T1 (sin T1/T2 nativa) | `45` | `22.50%` | `493222000` | `6.05%` |
| Sin pack abierto 0-NC/0-ND ni puente oficial (Ekovoz) | `9` | `4.50%` | `67478000` | `0.83%` |

#### Diagnóstico HRV por Causa Raíz (`gap_cause` · Horizonte 1 Macro *Push* vs. Horizonte 2 `Tier 4` *Pull*)

| Causa Raíz (HRV) | Países | % Países | Población | % Mundo |
| :--- | :---: | :---: | :---: | :---: |
| Cerrado T1 L1 #1 (66/66 en lengua mayoritaria) | `100` | `50.00%` | `6253813000` | `76.67%` |
| Puente literario diglósico / vehicular T1 (no equivalencia L1 plena) | `14` | `7.00%` | `924009000` | `11.33%` |
| Muro legal -ND / copyright en país con Biblia moderna | `60` | `30.00%` | `589157000` | `7.22%` |
| Reservado ruta sintética soberana (sin borradores externos) | `1` | `0.50%` | `19015000` | `0.23%` |
| Brecha estructural abierta (prioridad de Horizonte 1 / pull) | `25` | `12.50%` | `371228000` | `4.55%` |

> **Regla de 2 Horizontes (Power-Law + HRV):** *Horizonte 1 (empuje activo)* prioriza países y lenguas macro con oferta `0-NC/0-ND` madura y brecha estructural abierta; *Horizonte 2 (`Tier 4`)* opera por demanda comunitaria (*pull*, `$0/mes` en reposo) desde el Taller Soberano.

#### Alcance Geográfico por 12 Macrorregiones (`200` Países = `8,157.2M`)

| Región | Países | Pob. | `T1Majority` (países · % pob.) | `CoNac` | `T2/T3` | `Vehicular` | `SinPack` | Brecha Abierta (`H1`) |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| `R01` Latinoamérica y Caribe | `34` | `661.8M` | `34` (`100.0%`) | `0.0M` | `0.0M` | `0.0M` | `0` (`0.0M`) | `0` (`0.0M`) |
| `R02` Norteamérica | `2` | `385.2M` | `2` (`100.0%`) | `0.0M` | `0.0M` | `0.0M` | `0` (`0.0M`) | `0` (`0.0M`) |
| `R03` Europa Occidental y Mediterráneo | `25` | `432.2M` | `15` (`90.5%`) | `1.3M` | `12.9M` | `16.6M` | `1` (`10.0M`) | `0` (`0.0M`) |
| `R04` Europa Oriental y Balcanes | `21` | `314.0M` | `5` (`61.8%`) | `18.9M` | `68.7M` | `0.0M` | `5` (`32.5M`) | `0` (`0.0M`) |
| `R05` Asia Central y Cáucaso | `9` | `186.8M` | `0` (`0.0%`) | `27.8M` | `87.5M` | `67.8M` | `1` (`3.8M`) | `6` (`92.6M`) |
| `R06` Oriente Medio | `15` | `337.6M` | `10` (`61.9%`) | `85.9M` | `0.0M` | `42.6M` | `0` (`0.0M`) | `1` (`42.6M`) |
| `R07` Norte de África, Cuerno y Sahel | `17` | `558.3M` | `1` (`4.8%`) | `292.2M` | `0.0M` | `239.0M` | `0` (`0.0M`) | `5` (`83.8M`) |
| `R08` África Subsahariana | `37` | `955.1M` | `15` (`73.1%`) | `137.2M` | `16.8M` | `103.1M` | `0` (`0.0M`) | `11` (`131.1M`) |
| `R09` Asia del Sur | `7` | `1929.8M` | `3` (`85.7%`) | `274.4M` | `0.0M` | `1.3M` | `0` (`0.0M`) | `0` (`0.0M`) |
| `R10` Asia Oriental | `8` | `1656.1M` | `5` (`99.3%`) | `0.0M` | `0.0M` | `8.1M` | `1` (`3.5M`) | `1` (`3.5M`) |
| `R11` Sudeste Asiático | `11` | `695.2M` | `6` (`51.3%`) | `35.6M` | `283.5M` | `1.9M` | `1` (`17.6M`) | `1` (`17.6M`) |
| `R12` Oceanía y Pacífico | `14` | `45.2M` | `4` (`71.5%`) | `0.1M` | `0.0M` | `12.8M` | `0` (`0.0M`) | `0` (`0.0M`) |

> **Puente País vs. Lengua L1:** Países `T1Majority` sumados al 100% = `6253.8M` (`76.67%`) vs. hablantes L1 nativos en `T1` = `4399.9M` (`53.94%`); diferencia = **`1853.9M`** (minorías lingüísticas y otras lenguas nacionales dentro de países multilingües ya cubiertos en su L1 #1).

**Top 10 Países Prioritarios en Brecha (Arca de Noé `ISO 3166-1`):**
1. `RO` (Rumania) — `19.02M hab` (`R04`, `L1: ron`)
2. `KH` (Camboya) — `17.64M hab` (`R11`, `L1: khm`)
3. `GR` (Grecia) — `10.05M hab` (`R03`, `L1: ell`)
4. `BG` (Bulgaria) — `6.76M hab` (`R04`, `L1: bul`)
5. `GE` (Georgia) — `3.81M hab` (`R05`, `L1: kat`)
6. `MN` (Mongolia) — `3.48M hab` (`R10`, `L1: khk`)
7. `AL` (Albania) — `2.79M hab` (`R04`, `L1: als, sqi`)
8. `SI` (Eslovenia) — `2.12M hab` (`R04`, `L1: slv`)
9. `MK` (Macedonia del Norte) — `1.82M hab` (`R04`, `L1: mkd, als`)
10. `EG` (Egipto) — `116.54M hab` (`R07`, `L1: arz` · puente T1 `arb`)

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
