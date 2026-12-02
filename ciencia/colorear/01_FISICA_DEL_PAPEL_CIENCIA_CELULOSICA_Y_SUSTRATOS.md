# VOLUMEN 01: FÍSICA DEL PAPEL, CIENCIA CELULÓSICA Y SUSTRATOS
## Estructura Macromolecular de Fibras, Puentes de Hidrógeno, Porosidad Gurley, Rugosidad Sheffield y Teoría Óptica de Kubelka-Munk

**Ubicación:** `ciencia\01_FISICA_DEL_PAPEL_CIENCIA_CELULOSICA_Y_SUSTRATOS.md`  
**Estatus:** Edición Canónica Unificada (Física de Materiales y Sustratos)  
**Propósito:** Modelar la física de la red porosa celulósica del papel: desde los enlaces de puentes de hidrógeno entre microfibrillas y la anisotropía ortótropa de fabricación, hasta las propiedades mecánicas y ópticas que determinan la retención de ceras, la resistencia al desgarro bajo presión infantil y la opacidad contra el sangrado.

---

## 1. La Red Porosa Celulósica como Metamaterial

El papel no es una lámina continua homogénea, sino un **entramado estocástico bidimensional y tridimensional de fibras vegetales de celulosa entrelazadas y consolidadas mediante puentes de hidrógeno intermoleculares**:

```
      Fibra Celulósica A (Corte Longitudinal)
 ───[Glucosa]───[Glucosa]───[Glucosa]─── OH ········ O ───[Glucosa]─── Fibra B
                             │              Puente    │
                             OH ········ O   de       OH
                                        Hidrógeno
```

### 1.1. Química Macromolecular de la Celulosa
La celulosa es un polisacárido lineal homopolímero de monómeros de $\beta$-D-glucopiranosa unidos exclusivamente mediante enlaces glucosídicos $\beta-(1\to 4)$:

$$(C_6H_{10}O_5)_n, \quad DP \approx 1,000 - 3,000 \text{ (pulpa química procesada)}$$

* **Enlaces de Hidrógeno Intracatenarios:** Se forman entre el grupo hidroxilo en $C_3$ de un anillo y el oxígeno del anillo adyacente, dotando a la molécula individual de una gran rigidez conformacional.
* **Enlaces de Hidrógeno Intercatenarios:** Unen cadenas paralelas adyacentes formando **microfibrillas cristalinas** (zonas de alta densidad de empaquetamiento con módulo de Young $E_{\text{cristal}} \approx 130\text{ GPa}$, comparable al acero al carbono) alternadas con regiones amorfas flexibles.

### 1.2. Morfología de la Fibra: Coníferas (Softwood) vs. Latifoliadas (Hardwood)
La resistencia del papel infantil depende críticamente de la mezcla de pulpas:
* **Fibras de Coníferas (Pino, Abeto):** Longitud de fibra $L_f \approx 2.5 - 4.5\text{ mm}$, diámetro $d_f \approx 30 - 45\ \mu\text{m}$. Aportan la **armadura mecánica** y resistencia al desgarro (*tear resistance*).
* **Fibras de Latifoliadas (Eucalipto, Abedul):** Longitud de fibra $L_f \approx 0.8 - 1.5\text{ mm}$, diámetro $d_f \approx 15 - 25\ \mu\text{m}$. Aportan **densidad de empaquetamiento superficial, uniformidad de formación y tersura**.

---

## 2. Metrología Física del Sustrato Papelero

```mermaid
graph LR
    Papel[SUSTRATO PAPELERO PARA COLOREAR] --> Gramaje[Gramaje: GSM g/m²]
    Papel --> Calibre[Calibre y Bulk: cm³/g]
    Papel --> Rugosidad[Rugosidad Superficial: Sheffield / Bendtsen]
    Papel --> Porosidad[Permeabilidad al Aire: Gurley s]
    Papel --> Opacidad[Opacidad Óptica: Kubelka-Munk %]

    Gramaje --> Densidad[Masa por unidad de área: 75 vs 90 vs 120 g/m²]
    Rugosidad --> Dientes[Dientes mecánicos para cera y grafito]
    Porosidad --> Capilaridad[Velocidad de absorción de agua de plumones]
    Opacidad --> Contraste[Aislamiento visual del reverso]
```

### 2.1. Gramaje ($W_{\text{gsm}}$), Calibre ($t_{\text{cal}}$) y Bulk Específico ($V_{\text{sp}}$)
* **Gramaje ($W_{\text{gsm}}$):** Masa de papel por metro cuadrado ($g/m^2$).
  $$W_{\text{gsm}} = \frac{m_{\text{hoja}}}{A_{\text{hoja}}}$$
* **Calibre ($t_{\text{cal}}$):** Grosor físico de la hoja medido bajo compresión estandarizada de $50\text{ kPa}$ (en micrómetros, $\mu\text{m}$).
* **Bulk Específico ($V_{\text{sp}}$):** Relación de volumen ocupado por gramo de materia:
  $$V_{\text{sp}} = \frac{t_{\text{cal}} (\mu\text{m})}{W_{\text{gsm}} (g/m^2)} \quad \left[\frac{\text{cm}^3}{\text{g}}\right]$$
  Un papel con alto bulk ($V_{\text{sp}} \ge 1.3\text{ cm}^3/g$) ofrece mayor rigidez a la flexión sin aumentar excesivamente el peso total, ideal para cuadernillos infantiles que no deben doblarse al sostenerlos en el aire.

### 2.2. Rugosidad Superficial y Coeficiente de Retención de Pigmento
La transferencia de masa de un crayón de cera o lápiz de grafito requiere que la superficie del papel posea asperezas microscópicas ("dientes mecánicos") que corten y atrapen las partículas del aglutinante:

* **Medición Sheffield (TAPPI T538):** Flujo de aire filtrado entre dos anillos concéntricos colocados sobre el papel (en unidades Sheffield, SU).
* **Medición Bendtsen (ISO 8791-2):** Flujo en $ml/\text{min}$ bajo caída de presión de $1.47\text{ kPa}$.
  - **Papel Couché / Esmaltado ($< 50\text{ SU}$ o $< 30\text{ ml/min}$):** Superficie excesivamente pulida y plastificada por carbonato de calcio. **Completamente inadecuado para colorear**: los crayones patinan sin fricción y la tinta a base de agua forma charcos sin secar.
  - **Papel Offset Bond Estándar ($150 - 220\text{ SU}$ o $180 - 280\text{ ml/min}$):** Textura óptima que genera el agarre tribológico suficiente sin ser excesivamente abrasiva.
  - **Papel Prensa / Mecánico ($> 350\text{ SU}$):** Irregular, quebradizo, produce roturas prematuras en la punta de los lápices finos.

---

## 3. Teoría de Kubelka-Munk y la Opacidad del Sustrato

Para evitar que el dibujo del anverso o el coloreado del niño se transparente al reverso (*show-through* o *bleed-through* óptico), la opacidad del papel debe ser modelada mediante la teoría electrodinámica de dispersión de Kubelka-Munk:

```
                  Luz Incidente (I_0)
                          │
            ┌─────────────┴─────────────┐
            │ Superficie Superior        │
            │                           │
            │   Dispersión (S)          │  Fibras de Celulosa
            │   Absorción (K)           │  (Índice refracción n ≈ 1.53)
            │                           │
            │ Superficie Inferior        │
            └─────────────┬─────────────┘
                          │
                  Luz Transmitida (I_t)
```

La reflectancia difusa de una capa infinita de papel ($R_\infty$) y la transmisión de luz ($T$) están dadas por los coeficientes de dispersión específica ($S$) y absorción específica ($K$):

$$R_\infty = 1 + \frac{K}{S} - \sqrt{\left(\frac{K}{S}\right)^2 + 2\left(\frac{K}{S}\right)}$$

$$\text{Opacidad TAPPI} = \frac{R_0}{R_{0.89}} \times 100\%$$

Donde $R_0$ es la reflectancia con respaldo de cuerpo negro y $R_{0.89}$ con respaldo estándar reflectante.

| Tipo de Papel y Gramaje | Coeficiente $S$ ($m^2/kg$) | Opacidad TAPPI (\%) | Aptitud para Crayón | Aptitud para Marcador Agua (Doble Cara) |
|---|:---:|:---:|:---:|:---:|
| **Papel Periódico $45\text{ g/m}^2$** | $55 - 65$ | $82 - 86\%$ | Muy Pobre (se rasga) | Nula (traspaso total) |
| **Bond Copia $75\text{ g/m}^2$** | $40 - 48$ | $88 - 91\%$ | Aceptable (1 cara) | Inviable (traspaso severo) |
| **Offset Editorial $90\text{ g/m}^2$** | $45 - 52$ | $93 - 95\%$ | Excelente | Aceptable (tinta liviana) |
| **Dibujo Escolar $120\text{ g/m}^2$** | $50 - 58$ | $96 - 98\%$ | Óptima | Excelente (sin bleed) |
| **Cartulina Offset $160\text{ g/m}^2$** | $52 - 60$ | $\ge 99.2\%$ | Superior | Grado Arte Master |

---

## 4. Anisotropía de Fibra (Grano del Papel) e Higroexpansividad

En la máquina continua de papel Fourdrinier, las fibras se orientan preferentemente en la dirección de la cinta transportadora (**Dirección de Máquina - MD**), mientras que perpendicularmente se ubica la **Dirección Transversal - CD**:

* **Módulo de Young:** $E_{\text{MD}} \approx 1.8 - 2.5 \times E_{\text{CD}}$. El papel es más rígido a lo largo del grano.
* **Regla Universal de Encuadernación Ergonómica:** El grano del papel debe correr siempre **paralelo al lomo del libro (Grain Long)**. Si el grano corre perpendicular (Grain Short), el agua de los plumones produce ondulaciones incontrolables (*cockling*) y el lomo se comba irreversiblemente.

