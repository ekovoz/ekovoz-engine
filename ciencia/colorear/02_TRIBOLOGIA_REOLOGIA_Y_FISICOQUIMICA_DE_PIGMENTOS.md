# VOLUMEN 02: TRIBOLOGÍA, REOLOGÍA Y FISICOQUÍMICA DE PIGMENTOS INFANTILES
## Fisicoquímica de Ceras de Parafina, Ley de Desgaste de Archard en Lápices y Capilaridad de Washburn en Marcadores al Agua

**Ubicación:** `ciencia\02_TRIBOLOGIA_REOLOGIA_Y_FISICOQUIMICA_DE_PIGMENTOS.md`  
**Estatus:** Edición Canónica Unificada (Tribología y Reología del Trazo)  
**Propósito:** Modelar la física de contacto y transferencia de masa entre los tres medios de pigmentación infantil canónicos (crayón de cera, lápiz de color y marcador de fibra capilar) y la superficie porosa del papel: desde la termodinámica de parafinas y la dureza Shore hasta la cinética capilar de sangrado.

---

## 1. Clasificación Reológica y Química de los Medios de Coloreado

```mermaid
graph TD
    Medios[MEDIOS DE PIGMENTACIÓN INFANTIL] --> Cera[CRAYONES DE CERA SÓLIDA]
    Medios --> Lapiz[LÁPICES DE COLOR NÚCLEO ARCILLA/CERA]
    Medios --> Marcador[MARCADORES / PLUMONES CAPILARES]

    Cera --> CeraComp["Parafina (C20-C40) + Ácido Esteárico + Pigmento"]
    Lapiz --> LapizComp["Caolín + Aglutinante Celulósico/Cera + Pigmento Fino"]
    Marcador --> MarcadorComp["Tinta Acuosa + Glicerol + Colorantes Disueltos"]

    Cera --> CeraMec[Transferencia por Desgaste Abrasivo y Fluencia Plástica]
    Lapiz --> LapizMec[Cizallamiento y Depósito de Partículas en Microcavidades]
    Marcador --> MarcadorMec[Absorción Capilar Espontánea y Difusión Hidrodinámica]
```

---

## 2. Tribología del Crayón de Cera: Termodinámica y Desgaste de Archard

El crayón de cera inventado por Binney & Smith (Crayola, 1903) es un **material termoplástico blando** formulado con:
1. **Cera de Parafina ($C_n H_{2n+2}, n \sim 20 - 40$):** Hidrocarburo alifático con punto de fusión $T_m \approx 52 - 58^\circ\text{C}$.
2. **Ácido Esteárico ($C_{18}H_{36}O_2$):** Ácido graso saturado que eleva la dureza mecánica, regula la viscosidad en fundido y actúa como tensoactivo dispersante para los polvos de pigmento.
3. **Cargas Minerales:** Talco ($\text{Mg}_3\text{Si}_4\text{O}_{10}(\text{OH})_2$) o carbonato de calcio ($\text{CaCO}_3$) para dar consistencia y abaratar costos sin abrasividad.

### 2.1. Dinámica de Transferencia de Masa: La Ley de Desgaste de Archard Modificada
Al trazar sobre el papel, la punta del crayón experimenta una fuerza normal $F_N$ impuesta por la mano del niño y se desplaza una distancia $s$. La transferencia de volumen de pigmento $\Delta V$ a las crestas de la celulosa se rige por la ley tribológica de Archard:

$$\Delta V = K_{\text{desgaste}} \cdot \frac{F_N \cdot s}{H_{\text{crayón}}}$$

Donde $H_{\text{crayón}}$ es la dureza de indentación del material (dureza Brinell/Shore D) y $K_{\text{desgaste}}$ es el coeficiente de adherencia tribológica papel-cera:

* **Efecto de la Dureza ($H$):** Si el crayón es excesivamente duro (exceso de ácido esteárico o cargas minerales), el niño no logra depositar color sin ejercer fuerzas extremas ($F_N > 15\text{ N}$), produciendo fatiga muscular rápida en la eminencia tenar.
* **Efecto de Reblandecimiento por Fricción:** El calor disipado localmente por fricción en la punta eleva la temperatura microscópica:
  $$\Delta T = \frac{\mu \cdot F_N \cdot v}{4 J (\kappa_1 + \kappa_2) r_{\text{contacto}}}$$
  Aunque $\Delta T$ es de apenas $1 - 3^\circ\text{C}$, es suficiente para acercar la parafina a su temperatura de transición vítrea ($T_g$), provocando **fluencia plástica localizada y adhesión instantánea** a las fibras del papel.

---

## 3. Reología y Mecánica de Fractura en Lápices de Color

El núcleo (*lead*) de un lápiz de color moderno consiste en una suspensión sólida de partículas de pigmento suspendidas en una matriz de caolín (arcilla de silicato de aluminio hidratado), carboximetilcelulosa y micro-ceras.

```
       Corte Transversal del Núcleo del Lápiz bajo Carga Infantil
               Fuerza Descendente F_N (Niño: 10 - 25 N)
                          │
                          ▼
            [ Madera Protectora (Cedro) ]
            │     [ NÚCLEO DE COLOR ]   │
            └───────────┬───────────────┘
                        │  Momento Flector M = F_N · L_voladizo
                        ▼
                 [ Punta Afilada ] ──► Tensión de Rotura: σ_max = (M · y) / I_zz
```

### 3.1. Dureza del Trazo y Esfuerzo de Fractura
A diferencia de los lápices de grafito escolar graduados en escala HB, los lápices de color infantiles se diseñan con una matriz de baja rigidez:
* **Escala Shore D Óptima Infantil:** $D \approx 42 - 50$ (equivalente a suavidad 2B a 3B en grafito).
* **Módulo de Ruptura en Flexión ($\sigma_{\text{ruptura}}$):**
  $$\sigma_{\text{max}} = \frac{32 F_N \cdot L_{\text{punta}}}{\pi d_{\text{núcleo}}^3} \le \sigma_{\text{admisible}} \approx 25 - 35\text{ MPa}$$
* Si un niño pequeño (cuyo ángulo de ataque al papel es casi vertical, $\theta \approx 75 - 90^\circ$, o muy inclinado con palanca larga) presiona con $20\text{ N}$, un núcleo estándar de diámetro $d = 2.8\text{ mm}$ colapsa instantáneamente por cizallamiento. Por esta razón, para cohortes preescolares se requieren núcleos jumbo de $d \ge 3.8 - 4.5\text{ mm}$.

---

## 4. Hidrodinámica de Marcadores al Agua: Ley de Lucas-Washburn y Sangrado

Los marcadores infantiles emplean tintas hidrosolubles basadas en soluciones acuosas con tensioactivos y colorantes azoicos o ácidos libres de metales pesados.

```
                    Punta de Fieltro Saturada
                              │
                    ┌─────────┴─────────┐
                    │  Tinta Acuosa     │
                    └─────────┬─────────┘
                              ▼
  ══════════════════════════════════════════════════════ Superficie Papel
         │                                       │
  Difusión Lateral:                        Penetración Vertical:
  Efecto Pluma (Feathering)                Sangrado Trasero (Bleed-through)
  r_dif(t) ~ sqrt(t)                       z_pen(t) ~ sqrt(t)
         │                                       │
  ══════════════════════════════════════════════════════ Reverso del Papel
```

### 4.1. La Ecuación de Lucas-Washburn para Penetración Capilar
La red de fibras de celulosa forma una matriz de tubos capilares interconectados de radio hidrodinámico medio $r_{\text{poro}} \approx 1 - 5\ \mu\text{m}$. La penetración vertical de la tinta $z(t)$ en el papel en función del tiempo de contacto se rige por:

$$z(t) = \sqrt{\frac{\gamma_{\text{liq}} \cdot r_{\text{poro}} \cdot \cos\theta_{\text{contacto}}}{2 \eta_{\text{liq}}} \cdot t}$$

Donde:
* $\gamma_{\text{liq}}$: Tensión superficial de la tinta acuosa ($\sim 30 - 45\text{ mN/m}$ con tensioactivo).
* $\theta_{\text{contacto}}$: Ángulo de contacto líquido-celulosa ($\theta \to 0$ en papel no encolado, absorción instantánea).
* $\eta_{\text{liq}}$: Viscosidad dinámica de la tinta ($\sim 2 - 4\text{ mPa}\cdot\text{s}$).
* $t$: Tiempo que el niño mantiene la punta apoyada sobre un mismo punto ($t_{\text{contacto}} \sim 0.5 - 3.0\text{ segundos}$ en pausas infantiles).

### 4.2. Consecuencias Físicas: Sangrado (*Bleed-Through*) y Efecto Pluma (*Feathering*)
1. **Sangrado Vertical:** Si el calibre del papel es $t_{\text{cal}} \approx 95\ \mu\text{m}$ (típico bond de $75\text{ g/m}^2$) y el tiempo de residencia es $t > 0.4\text{ s}$, la onda de penetración alcanza el fondo:
   $$z(t) \ge t_{\text{cal}} \implies \text{El pigmento atraviesa el 100\% del sustrato}$$
   Manchando la mesa y la ilustración posterior.
2. **Efecto Pluma Lateral:** La tinta se difunde radialmente por anisotropía de las fibras, transformando una línea nítida en un borde irregular dentado, destruyendo el contorno geométrico de la ilustración.

---

## 5. Tabla Comparativa de Rendimiento y Recomendaciones de Sustrato

| Medio de Coloreado | Presión Normal Típica ($F_N$) | Transferencia de Color | Riesgo de Daño al Papel | Sustrato Mínimo Requerido |
|---|:---:|:---:|:---:|:---:|
| **Crayón de Cera Triangular** | $5 – 15\text{ N}$ | Excelente en papel con dientes | Muy bajo (no perfora) | Bond $75\text{ g/m}^2$ a 1 cara |
| **Lápiz de Color 2B Suave** | $8 – 20\text{ N}$ | Media (requiere capas) | Bajo (marca surco físico) | Offset $90\text{ g/m}^2$ |
| **Lápiz Duro Comercial (HB/H)** | $15 – 25\text{ N}$ | Pobre (color deslavado) | Alto (rasga o deforma) | No recomendado en niños |
| **Marcador Fieltro Base Agua** | $2 – 8\text{ N}$ | Saturación instantánea | Crítico por sangrado | Offset $\ge 120\text{ g/m}^2$ o Hoja suelta |
