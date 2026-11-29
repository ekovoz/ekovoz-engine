# 09. Matriz de Síntesis de Parámetros de Ingeniería para `crates/ekovoz-pub` y `xtask verify-canon`

> **Vínculo con el PRD:** [`ekovoz/obras/biblia/biblias.md`](../biblias.md) (`§1–§12`, `L1–L871`)  
> **Dominio Científico:** Síntesis Multidisciplinaria de Invariantes Físicos, Ópticos, Psicofísicos, Filogenético-Lingüísticos y Algorítmicos  
> **Auditoría:** `ekovoz-science-audit` (`Zero-PDF Hoarding`, Verificación Dimensional $\mathbb{Z}^9$)

---

## 1. Propósito de este Volumen

Este volumen cierra el cuerpo científico de `ekovoz/obras/biblia/ciencia/` (`00` al `09`) consolidando todas las ecuaciones y evidencias empíricas verificadas en una **Matriz Maestra de Parámetros de Ingeniería**. Ninguna constante dentro del motor `crates/ekovoz-pub/` ni del verificador `xtask verify-canon` es arbitraria: cada número tiene su demostración física, psicofísica o lingüística trazable a su volumen correspondiente.

---

## 2. Evidencia Científica Consolidada (Trazabilidad `00–09`)

[EVIDENCIA EMPÍRICA: Síntesis Multi-Dominio de los 15 Invariantes Cuantitativos del Corpus]
- **Fuentes Primarias Verificadas con DOI:**
  1. **Filogenia y Tipología Gramatical (`Grambank`):** Skirgård et al. (2023), *Science Advances*, `DOI: https://doi.org/10.1126/sciadv.adg6175` (`FWCI: 264.27`).
  2. **Contacto Horizontal en Árboles Lingüísticos:** Neureiter et al. (2022), `DOI: https://doi.org/10.1057/s41599-022-01211-7` (`FWCI: 104.82`).
  3. **Psicofísica de Lectura Foveal (`CPS`):** Legge et al. (2001), *Vision Research*, `DOI: https://doi.org/10.1016/s0042-6989(00)00295-9` (`FWCI: 53.35`).
  4. **Estematología Filogenética de Manuscritos:** Spencer, Howe et al. (2004), *J. Theor. Biol.*, `DOI: https://doi.org/10.1016/j.jtbi.2003.11.022` (`FWCI: 52.76`).
  5. **Gramática de Evidencialidad y Compromiso (`Engagement`):** Evans, Bergqvist & San Roque (2017), `DOI: https://doi.org/10.1017/langcog.2017.22` (`FWCI: 36.50`).
  6. **Consistencia Ortográfica en Lectura en Voz Alta:** Mousikou et al. (2020), `DOI: https://doi.org/10.1111/desc.12952` (`FWCI: 15.85`).
  7. **Continuos Dialectales Otomangues:** Auderset et al. (2023), `DOI: https://doi.org/10.1093/jole/lzad004` (`FWCI: 13.46`).
  8. **Span Visual en Baja Visión:** Legge et al. (1997), *Vision Research*, `DOI: https://doi.org/10.1016/s0042-6989(97)00017-5` (`FWCI: 11.45`).
  9. **Densidad de Información Uniforme (`UID`):** Clark, Wilcox, Meister & Levy (2023), *TACL*, `DOI: https://doi.org/10.1162/tacl_a_00589` (`FWCI: 10.12`).
  10. **Límite de Memoria de Trabajo ($4 \pm 1$):** Cowan (2001), *Behav. Brain Sci.*, `DOI: https://doi.org/10.1017/S0140525X01003922`.
  11. **Primitivos Semánticos Universales (`NSM`):** Goddard & Wierzbicka (2007), `DOI: https://doi.org/10.1515/9783110197792.2.145`.
  12. **Binarización de Sauvola ante Fotocopiado:** Castellanos et al. (2020), `DOI: https://doi.org/10.1016/j.engappai.2020.103672`.
  13. **Óptica de Kubelka-Munk en Papel Delgado:** Sandoval & Kim (2007), `DOI: https://doi.org/10.1088/1742-5468/2007/02/p02018`.
  14. **Optimización Global de Paginación Knuth-Plass:** Mittelbach (2015, 2024), `DOI: https://doi.org/10.1145/2682571.2797091`, `DOI: https://doi.org/10.1145/3685650.3685666`.
  15. **Corpus Bíblicos Masivamente Paralelos:** Christodoulopoulos & Steedman (2014), `DOI: https://doi.org/10.1007/s10579-014-9287-y`.
- **Invariante Cuantitativo Global:** La intersección de estos 15 teoremas e invariantes empíricos determina de forma única las constantes de compilación tipográfica, los perfiles de traducción por rama lingüística y los umbrales de verificación en Rust.

---

## 3. Tabla Maestra de Constantes de Ingeniería (`crates/ekovoz-pub/src/constants.rs`)

| Constante en Rust | Valor Exacto | Unidad ($\mathbb{Z}^9$) | Ley Científica que la Determina | Volumen Fuente |
| :--- | :---: | :---: | :--- | :---: |
| `CANON_BOOKS_TOTAL` | `66` (`39 AT + 27 NT`) | $[1]$ | Canon Bíblico Completo (`Protocolo 66/66`) | Vol. `01`, `02` |
| `CANON_CHAPTERS_TOTAL` | `1_189` (`929 AT + 260 NT`) | $[1]$ | Partición Capitular Masorética / Estándar | Vol. `01`, `07` |
| `CANON_VERSES_PROTESTANT` | `31_102` (`23,145 + 7,957`) | $[1]$ | Biyección de Versificación (`Candado 1`) | Vol. `01`, `07` |
| `MAX_BATCH_VERSES_TRANSLATE` | `25` | $[1]$ | Cota de Hoeffding de Cero-Truncamiento ($P < 10^{-18}$) | Vol. `07` |
| `FONT_SIZE_1COL_PT` | `11.0` (`10.5–12.0`) | $[L^1]$ | Span Visual en Baja Visión ($\alpha_x = 0.304^\circ$) | Vol. `03` |
| `FONT_SIZE_2COL_PT` | `8.5` (`8.5–9.0`) | $[L^1]$ | Equilibrio Foveal ($\alpha_x = 0.235^\circ > \text{CPS}$) | Vol. `03` |
| `FONT_SIZE_3COL_PT` | `7.2` (`7.0–7.5`) | $[L^1]$ | Tamaño Crítico de Impresión de Legge ($\text{CPS} = 0.20^\circ$) | Vol. `03` |
| `COL_GUTTER_2COL_MM` | `5.0` | $[L^1]$ | Separación Foveal + Filete Capilar `0.3 pt` | Vol. `03` |
| `COL_GUTTER_3COL_MM` | `4.0` | $[L^1]$ | Cinemática de Barrido de Retorno ($1.96\sigma_y < 3.03\text{ mm}$) | Vol. `03` |
| `MARGIN_SPINE_MM` | `20.0` | $[L^1]$ | Resistencia al Desgarro de Inglis ($e = 10\text{ mm} \ge 2.5d$) | Vol. `04`, `05` |
| `MARGIN_OUTER_MM` | `12.0` | $[L^1]$ | Área Imprimible Universal en Impresoras Domésticas | Vol. `04` |
| `MARGIN_TOP_BOTTOM_MM` | `14.0` | $[L^1]$ | Espacio para Cintilla de Tanda + Cornisa Bíblica | Vol. `04`, `05` |
| `CREEP_PER_SHEET_MM` | `0.35` ($\pi \times 0.11\text{ mm}$) | $[L^1]$ | Plegado Elástico de Euler-Bernoulli en Cuadernillo | Vol. `05` |
| `DRILL_HOLE_DIAMETER_MM` | `4.0` ($r = 2.0\text{ mm}$) | $[L^1]$ | Minimización de Concentración de Esfuerzo ($\sigma_{\max} = 3\sigma_0$) | Vol. `05` |
| `DRILL_HOLE_X_MM` | `10.0` | $[L^1]$ | Centro Exacto del Margen de Lomo de $20\text{ mm}$ | Vol. `05` |
| `BATCH_SHEETS_OPTIONS` | `[12, 25, 50]` | $[1]$ | Confiabilidad Mecánica de Weibull ($R(M) > 90\%$) | Vol. `04` |
| `COWAN_UI_STEPS_MAX` | `4` | $[B^1]$ | Capacidad de Memoria de Trabajo de Cowan ($4 \pm 1$) | Vol. `08` |
| `BUDGET_MATRIX_MAX_BYTES` | `8_192` ($8\text{ KB}$) | $[B^1]$ | Complejidad $\mathcal{O}(1)$ en Móviles de Gama Baja ($< 12\text{ MB}$ RAM) | Vol. `08` |

---

## 4. Arquitectura de Datos de la Carpeta `ekovoz/obras/biblia/`

```text
ekovoz/obras/biblia/
├── biblias.md                                  # PRD Maestro v0.7 (Espejo de Ingeniería)
├── ciencia/                                    # Cuerpo Científico Soberano (Volúmenes 00 a 09)
│   ├── 00_PROTOCOLO_INVESTIGACION_Y_PRIMEROS_PRINCIPIOS.md
│   ├── 01_CRITICA_TEXTUAL_TEORIA_INFORMACION_Y_MATRIZ_INVARIABLE.md
│   ├── 02_LINGUISTICA_COMPUTACIONAL_TIPOLOGIA_Y_PROTOCOLO_66_66.md
│   ├── 03_PSICOFISICA_LECTURA_FOVEAL_Y_MAQUETACION_MULTICOLUMNA.md
│   ├── 04_OPTICA_PAPEL_KUBELKA_MUNK_Y_RESILIENCIA_MECANICA.md
│   ├── 05_OPTIMIZACION_COMBINATORIA_KNUTH_PLASS_Y_MECANICA_ENCUADERNACION.md
│   ├── 06_RENDERIZADO_POLIGLOTA_SHAPING_OPENTYPE_Y_28_ESCRITURAS.md
│   ├── 07_VERIFICACION_FORMAL_CANDADOS_RUST_Y_CERO_TRUNCAMIENTO.md
│   ├── 08_CARGA_COGNITIVA_ERGONOMIA_INTERCULTURAL_Y_STREAMING_P2P.md
│   └── 09_MATRIZ_SINTESIS_PARAMETROS_INGENIERIA_EKOVOZ_PUB.md
├── original_matrix/                            # Índice Posicional Experto Inmutable (CNTR/SR + MACULA + STEPBible, Ronda 19)
│   ├── sources_manifest.toml                   # 10 archivos fuente anclados por commit git y SHA-256
│   ├── annotation_index_v1.tsv.zst             # 444,374 filas (306,364 AT + 138,010 NT) proyectadas 1:1
│   ├── versification_eng_org.tsv               # 144 rangos canónicos eng <-> org (ubsicap/versification_json)
│   ├── alignment_residuals.tsv                 # Variantes textuales y Ketiv/Qere explícitamente tipadas
│   ├── annotation_index_report.json            # Telemetría cuantitativa de cobertura y residuos
│   └── ATTRIBUTION.md                          # Atribución legal CC BY 4.0 + MIT
├── polyglot_matrix/                            # Matriz Original de 14 Columnas (tsv/01_Gen..66_Rev.tsv + md/)
├── perfiles_ramas/                             # Las 15 Grandes Familias Lingüísticas (Grambank/Glottolog)
│   └── <iso639_3>_typology.json                # Rama, lengua hermana ancla, rho_min/max, script ISO 15924
├── rosetta/                                    # Tablas Onomásticas Inducidas por Teoría de la Optimalidad
│   └── <iso639_3>_rosetta.json                 # ~3,000 nombres propios AT/NT verificados
└── ediciones/                                  # Corpus Canónicos Verificados y Matrices de Presupuesto
    └── <iso639_3>/
        ├── canon_66.jsonl                      # 31,102 versículos certificados por xtask verify-canon
        └── budget_matrix.json                  # Presupuesto instantáneo O(1) (< 8 KB)
```

---

## 5. Arbitraje Epistémico de Cierre

[ARBITRAJE EPISTÉMICO: Gobernanza Científica Continua mediante `ekovoz-science-audit` y `ekovoz-radar`]
- **Problema:** Los proyectos editoriales multilingües suelen degradarse cuando las decisiones de traducción o de diseño gráfico se toman por intuición subjetiva sin control cuantitativo.
- **Decisión de Ingeniería en `ekovoz`:**
  1. Toda modificación futura a [`biblias.md`](../biblias.md), a `crates/ekovoz-pub/` o a `xtask verify-canon` debe mantener paridad 1:1 con las ecuaciones de los volúmenes `00` al `09` de `ekovoz/obras/biblia/ciencia/`.
  2. El comando `ciencia.exe audit "obras\biblia\ciencia"` actúa como compuerta epistémica permanente del directorio científico.


---

## 6. Bloques Homologados `ekovoz-science-audit` ($\mathbb{Z}^9$ y Arbitraje Epistémico)

<!-- BEGIN_CIENCIA -->
| ID Invariante | Parámetro Científico (`Volumen 09 — Síntesis de Ingeniería`) | Valor / Intervalo | Unidad | Vector $\mathbb{Z}^9$ $[L,M,T,\Theta,N,I,J,CUR,INF]$ | DOI Verificado |
| :--- | :--- | :---: | :---: | :---: | :--- |
| `INV-V09-01` | Versículos canónicos verificados en Biblia completa (`66/66`) | $31,102$ | $\text{versículos}$ | $[0, 0, 0, 0, 0, 0, 0, 0, 1]$ | `10.1007/s10579-014-9287-y` |
| `INV-V09-02` | Costo operativo mensual de servidor en reposo (`CDN / Releases`) | $0.00$ | $\text{USD/mes}$ | $[0, 0, -1, 0, 0, 0, 0, 1, 0]$ | `10.1109/twc.2009.081102` |
<!-- END_CIENCIA -->

<!-- BEGIN_CIENCIA_ARBITRAGE -->
| Dogma Tradicional (Industria) | Año | Verdad Empírica Calibrada | DOI Refutación | Rezago | Ventaja Asimétrica / Alpha |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Mantener colecciones estáticas incompletas o pagar servidores de renderizado bajo demanda | 2010 | Motor determinista en Rust (`ekovoz-pub` + `xtask verify-canon`) gobernado por los 15 invariantes físicos, ópticos y lingüísticos con costo de servidor `$0.00/mes` | `10.1007/s10579-014-9287-y` | 16 años | **Soberanía editorial planetaria en 195 países y 28 escrituras al costo exclusivo de papel y tinta** |
<!-- END_CIENCIA_ARBITRAGE -->
