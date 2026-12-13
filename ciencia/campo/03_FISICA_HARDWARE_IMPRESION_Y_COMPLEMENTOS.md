# 🔬 Física del Hardware de Impresión, CAPEX Comunitario y Complementariedad Supermodular (`ekovoz-science-audit v2.0`)

> **Ubicación Canónica:** `ekovoz/ciencia/campo/03_FISICA_HARDWARE_IMPRESION_Y_COMPLEMENTOS.md`  
> **Marco Científico:** Protocolo `ekovoz-science-audit v2.0` (`Paso 0` metrológico + límites dimensionales $\mathbb{Z}^9$ + contrafactuales + Test Post-Retiro)  
> **Postura del Proyecto:** **Ekovoz** es un motor de R&D de escala planetaria abiertamente orientado a distribuir el cristianismo (*Biblia Políglota 7,164*, *Los Felices 27*, *Evangelios 52 hojas*) sin disfrazarse de ONG ni depender de favores corporativos.

---

## §0. Metrología del Constructo (Antes de Hablar de "Fabricantes")

Un error frecuente al analizar el hardware de impresión es confundir cuatro magnitudes físicas y económicas distintas:

1. **CAPEX de Adquisición (`$CUR` único) vs. OPEX por Página (`$CUR / hoja`):** Ekovoz reduce el software a `$0.00/mes` y optimiza tinta/celulosa (`Vol. 21`), pero **traslada el CAPEX de la impresora (`$150–$220 USD`)** a la papelería local (ya amortizada) o a la comunidad rural.
2. **Potencia Pico de Fusor (`W = m²·kg·s⁻³`) vs. Energía por Hoja (`J`):** En zonas rurales sin red eléctrica estable (`R2` / `R5`), la restricción vinculante (*HRV*) no es el costo del kWh sino la **potencia pico instantánea** del inversor solar (`10–30 W` piezo/inkjet vs. `370–500 W+` láser mono vs. `1,000–2,000 W` copiadora oficina).
3. **Consumible Abierto vs. Consumible Cautivo (RFID / Chip DRM):** No es lo mismo tinta embotellada abierta (`~$0.002/pág`) que cartucho DRM o cinta de transferencia térmica con chip RFID (`$0.20–$0.28/pág`).
4. **Permanencia Documental vs. Impresión Efímera:** Una Biblia impresa exige estabilidad de archivo por años frente a sol, calor y humedad; una hoja semanal de colorear admite márgenes distintos, pero el papel térmico directo convencional se degrada en meses (`10.1002/adma.202309344`).

---

## §1. Supuestos Ocultos y Comparativa Física de las 6 Arquitecturas de Hardware

| Arquitectura / Referentes Reales | Potencia Activa (`[2,1,-3,...]`) | Apto Solar Barato / Portabilidad | Costo Consumible / Pág *(sin papel)* | Permanencia Archivo | Falla Crítica / Umbral de Fase |
| :--- | :---: | :--- | :---: | :---: | :--- |
| **1. Piezo *Heat-Free* Tanque Continuo** (`Epson EcoTank` — #1 global inkjet `34.1%`, `>100M` uds) | `10–30 W` (`0.02 kW`, standby `~2–3 W`) | **Sí** (inversor solar doméstico pequeño) | **`~$0.002/pág`** (`4,000–6,000` págs/botella) | Alta (tinta pigmento negro) | Cabezal piezoeléctrico permanente: **si pasa semanas sin imprimir se tapa**; imprimir cada domingo (*Evangelios 52*) lo mantiene sano |
| **2. Inyección Térmica Tanque Continuo** (`HP Smart Tank` / `Canon MegaTank`) | `10–30 W` (`0.02 kW`, standby `~2–3.5 W`, sleep `~0.8–1.1 W`) | **Sí** (inversor solar doméstico pequeño) | **`~$0.002/pág`** (`$40–$60` set, `4,000–8,000` págs) | Alta | **Ventaja en aldeas intermitentes:** cabezales térmicos reemplazables por el usuario (`~$15–$25`) tras meses de inactividad |
| **3. Láser Mono Recargable** (`Pantum` China / `Brother`) | `370–500 W+` (`0.50 kW`, standby `~38 W`) | **No** en solar barato (pico fusor); óptimo red urbana `R1` | `~$0.006–$0.015/pág` (polvo DIY `$10–$20` / `1,000–1,600` págs) | Permanente (tóner fundido al papel) | **Cero secado** tras meses parado; ideal papelería e iglesia urbana con red eléctrica estable |
| **4. Transferencia Térmica Portátil sobre Bond** (`HPRT MT800` China) | Batería `7.4 V · 2000 mAh` USB-C (`~70` hojas/carga) | **Máxima** (`766 g` con cinta, mochila `R5` sin red) | **`$0.20–$0.28/pág`** (cinta cera RFID `$9–$12.50` / `45–48` hojas) | Permanente sobre bond normal (`300 DPI`) | **Mito refutado para volumen:** `100×` más caro/pág que tanque continuo (`$50–$70` solo en cintas por 1 Biblia). Útil únicamente para `1–10` hojas de emergencia móvil |
| **5. Térmica Directa Portátil** (`Phomemo` / `PeriPage`) | Batería USB-C | `< 700 g`, cero tinta líquida | `$0.08–$0.15/pág` (papel térmico) | **Baja** (borrado por UV/calor `6–36` meses) | Descartada para Biblias y estudio durable; salvo materiales fotónicos avanzados (`10.1002/adma.202309344`), el papel térmico común falla al calor tropical |
| **6. Duplicador Digital / Esténcil** (`Rongda` China / `Riso`) | `150–300 W` (`85–95%` menos que láser MFP `1–2 kW`, sin fusor) | Planta / centro regional (`60–150 ppm`) | **`$0.002–$0.005/pág`** en tirajes **`>= 30–500` copias** | Alta (tinta base soya/aceite) | Curva no lineal: caro para `1–5` copias (costo del máster), imbatible de `30` a `5,000` copias del mismo Evangelio/hoja |

### Refutación Explícita de Dos Mitos de Hardware

1. **Mito del *"gadget portátil chino barato para imprimir Biblias en mochila"*:** Aunque `HPRT MT800` imprime sobre papel bond normal a `300 DPI` y pesa `766 g` con batería USB-C, su cinta térmica con chip RFID rinde apenas `45–48` hojas a `$9–$12.50 USD` por rollo (`$0.20–$0.28 USD/pág`). Imprimir 1 Biblia `4N` de `250` hojas costaría `$50–$70 USD` **solo en cintas** — más caro que comprar una Biblia importada en librería. Queda acotada estrictamente a micro-emergencias (`1–10` hojas) en movilidad extrema.
2. **Mito de *"todo fabricante de impresoras es enemigo (cártel)"*:** El modelo *razor-and-blades* ocurre en cartuchos DRM y cintas RFID, **no** en impresoras de tanque continuo (`Epson EcoTank`, `HP Smart Tank`, `Canon MegaTank`), láser económico recargable (`Pantum`) ni duplicadores (`Rongda/Riso`), donde el fabricante gana en la **adopción del hardware + volumen recurrente de tinta abierta**.

---

## §2. Teoría de Ecosistemas y Complementariedad Supermodular (Sin Convenios Frágiles)

La literatura de estrategia industrial confirma por qué Ekovoz y los fabricantes de hardware de impresión tienen una **relación de complementariedad supermodular** (*Jacobides, Cennamo & Gawer, Strategic Management Journal 2018*, DOI [`10.1002/smj.2904`](https://doi.org/10.1002/smj.2904), `5,445` citas, `FWCI 279.28`): dos bienes $A$ (motor R&D de impresión bíblica/infantil multilingüe) y $B$ (hardware de tanque continuo o duplicador) son complementos supermodulares cuando el valor conjunto $V(A,B) > V(A) + V(B)$ sin requerir integración jerárquica ni subordinación editorial.

A la vez, *Platform Governance & Complementors' Multihoming* (*J. Management 2021*, DOI [`10.1177/0149206320988337`](https://doi.org/10.1177/0149206320988337), `238` citas) y *Managing Ecosystem Emergence* (*SMJ 2022*, DOI [`10.1002/smj.3449`](https://doi.org/10.1002/smj.3449), `216` citas) establecen la regla arquitectónica de supervivencia para Ekovoz:

* **Multihoming Total y Cero Lock-In de Marca:** Ekovoz emite PDF binario estándar (`%PDF-1.4`, `StreamingPdfSession`, `<= 14 MB` RAM en navegador) con trazos `>= 0.75 pt` y perfiles `Simplex` / `4N`. No depende de SDKs propietarios, apps cerradas ni drivers de un solo fabricante.
* **Por Qué Existe Brecha de R&D en OEMs (Especialmente Chinos y Mercados Emergentes):** En un mercado global de periféricos en contracción (`-7% YoY` IDC 2026), los segmentos en crecimiento son **tanque continuo** y **mercados emergentes (APAC, LatAm, África)** (`Epson #1 global 34.1%`). El cristianismo global aporta demanda orgánica semanal de **52 domingos/año**; al mismo tiempo, casi ningún OEM económico (`Pantum`, `Rongda`, marcas chinas de tanque) tiene un motor móvil `1.7 MB` WASM capaz de moldear `31` escrituras (`rustybuzz GSUB/GPOS` + `unicode-bidi UAX#9`), imponer cuadernillos `4N` RTL y garantizar legibilidad a `4ª` fotocopia (`MTF³ + Sauvola`).

---

## §3. Test Post-Retiro, Escenario Adverso (`Escenario D`) y Frontera de Selección por Régimen

* **Test Post-Retiro:** Si mañana desapareciera cualquier marca o convenio externo, la iglesia/comunidad conserva su impresora comprada en propiedad (`EcoTank`/`Smart Tank`/`Pantum`/`Rongda`) + sus `.ekpack` y PDFs offline en `IndexedDB`/USB. Cero pérdida operativa.
* **Escenario Adverso (`Escenario D` — $\Delta W < 0$):**
  1. *Riesgo de atadura OEM:* Si Ekovoz optimizara código para una API o cartucho propietario de un fabricante, perdería portabilidad y sufriría *hold-up* ante alzas de tinta o cierres de SDK. **Mitigación:** 100% PDF estándar abierto + `multihoming`.
  2. *Riesgo de compra equivocada de hardware en campo:* Enviar una impresora láser `500 W` a una aldea solar, una `EcoTank` a un sitio que imprime 2 veces al año (cabezal tapado), o una `HPRT MT800` para imprimir Biblias completas (`$0.25/pág`). **Mitigación:** Árbol de decisión físico determinista:
     - **Red urbana / papelería / uso intermitente:** Láser mono recargable (`Pantum`/`Brother`, `0` secado) o papelería existente (`$0` CAPEX).
     - **Aldea / energía solar `10–30 W` + uso semanal (*Evangelios 52*):** Piezo *Heat-Free* (`Epson EcoTank`) o Inyección Térmica (`HP Smart Tank` / `Canon MegaTank`; preferir cabezal reemplazable si habrá pausas `> 1` mes).
     - **Centro regional / distrito (`>= 30–5,000` copias por tanda):** Duplicador digital (`Rongda` / `Riso`, `150–300 W`, `$0.002–$0.005/pág`).

<!-- BEGIN_CIENCIA -->
| ID Invariante | Constructo Físico / Ecosistema | Valor / Umbral | Unidad Nativa | Vector $\mathbb{Z}^9$ $[L,M,T,\Theta,N,I,J,CUR,INF]$ | Respaldo / Fuente Verificada |
| :--- | :--- | :---: | :---: | :---: | :--- |
| `INV-HW-01` | Potencia activa impresora tanque continuo (`EcoTank` / `Smart Tank`) | $20$ (`10–30`) | $\text{W}$ (`0.02 kW`) | $[2, 1, -3, 0, 0, 0, 0, 0, 0]$ | Especificación OEM (`verify-dim`: `0.000000%` desv.) |
| `INV-HW-02` | Potencia activa láser mono compacta (`Pantum`) | $500$ (`370–500`) | $\text{W}$ (`0.50 kW`) | $[2, 1, -3, 0, 0, 0, 0, 0, 0]$ | Especificación `Pantum` (`verify-dim`: `0.000000%` desv.) |
| `INV-HW-03` | Costo marginal de tinta en tanque continuo (`4,000–6,000` págs/botella) | $0.002$ | $\text{USD/pág}$ | $[0, 0, 0, 0, 0, 0, 0, 1, 0]$ | Rendimiento oficial `HP GT53 / Epson EcoTank` |
| `INV-HW-04` | Costo marginal cinta transferencia térmica RFID (`HPRT MT800`, `45–48` hojas) | $0.20\text{–}0.28$ | $\text{USD/pág}$ | $[0, 0, 0, 0, 0, 0, 0, 1, 0]$ | Especificación consumible `HPRT MT800` |
| `INV-HW-05` | Umbral mínimo de tiraje eficiente en duplicador digital (`Rongda`/`Riso`) | $\ge 30$ | $\text{copias/máster}$ | $[0, 0, 0, 0, 0, 0, 0, 0, 0]$ | Economía de amortización de máster (`150–300 W`) |
| `INV-HW-06` | Complementariedad supermodular sin subordinación (*multihoming*) | $V(A,B) > V(A)+V(B)$ | $\text{adimensional}$ | $[0, 0, 0, 0, 0, 0, 0, 0, 0]$ | `10.1002/smj.2904` & `10.1177/0149206320988337` |
<!-- END_CIENCIA -->
