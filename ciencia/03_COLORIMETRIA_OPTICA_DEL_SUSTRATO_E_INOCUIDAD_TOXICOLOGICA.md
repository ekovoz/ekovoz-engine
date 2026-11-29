# VOLUMEN 03: COLORIMETRÍA, ÓPTICA DEL SUSTRATO E INOCUIDAD TOXICOLÓGICA
## Espacio CIE L*a*b*, Blancura ISO, Contraste de Michelson, Estándares Toxicológicos Pediátricos (EN 71-3 / ASTM D-4236) y Migración de Metales Pesados

**Ubicación:** `ciencia\03_COLORIMETRIA_OPTICA_DEL_SUSTRATO_E_INOCUIDAD_TOXICOLOGICA.md`  
**Estatus:** Edición Canónica Unificada (Colorimetría, Espectrofotometría y Toxicología)  
**Propósito:** Proporcionar los fundamentos físicos de la óptica del papel y el color infantil, modelar la percepción de contraste de contornos y establecer los criterios toxicológicos rigurosos de inocuidad pediátrica frente a la ingesta accidental o contacto dérmico continuo.

---

## 1. Óptica del Sustrato: Blancura ISO, CIE Whiteness y Agentes OBA

La percepción de saturación cromática de los colores que deposita el niño depende intrínsecamente del fondo reflectante proporcionado por el papel:

```
                      Espectro Visible (400 - 700 nm)
              UV (360 nm) ──► [ OBA en Papel ] ──► Emisión Azul (440 nm)
                                                       │
                                                       ▼
                                            CIE Whiteness (W_CIE > 140)
                                            ISO Brightness (R_457 > 95%)
```

### 1.1. Blancura ISO ($R_{457}$) vs. Blancura CIE ($W_{\text{CIE}}$)
* **ISO Brightness (ISO 2470):** Mide la reflectancia difusa del papel a una longitud de onda específica centrada en el azul ($457\text{ nm}$). Se calibró originalmente para cuantificar la efectividad del blanqueo de pulpa celulósica.
* **CIE Whiteness (ISO 11475):** Modela la apariencia visual humana de blancura bajo iluminación D65 (luz de día):
  $$W_{\text{CIE}} = Y + 800 (x_n - x) + 1700 (y_n - y)$$
  Donde $Y$ es la luminancia tristímulo y $(x, y)$ son las coordenadas cromáticas.

### 1.2. Agentes de Blanqueo Óptico (OBAs) y Fatiga Ocular Infantil
La mayoría de los papeles de oficina ultra-blancos contienen **derivados de estilbeno (OBAs)** que absorben radiación ultravioleta no visible ($\sim 360\text{ nm}$) y la reemiten por fluorescencia en el rango azul ($\sim 440\text{ nm}$), logrando $W_{\text{CIE}} > 160\%$.
* **Patología Visual:** En niños pequeños, el cristalino es extraordinariamente transparente a la luz azul. Un papel con exceso de fluorescencia OBA produce **deslumbramiento por dispersión intraocular y fatiga visual rápida**.
* **Recomendación Canónica:** Se recomienda papel offset libre de ácido (*acid-free*) con un matiz ligeramente cálido natural:
  $$W_{\text{CIE}} \approx 120 - 135\%, \quad b^* \in [0.0, +1.5]$$
  Proporcionando un contraste descansado que protege la retina inmadura.

---

## 2. Contraste de Luminancia: Reconocimiento Gestáltico del Borde

Para que el sistema visual del niño segregue la figura del fondo y localice el borde a velocidad refleja, el contraste entre la línea impresa y el papel debe superar el umbral de discriminación de la vía magnocelular visual.

```mermaid
graph LR
    Luz[Iluminación Ambiental] --> PapelRef[Luminancia Sustrato: L_max]
    Luz --> TrazoRef[Luminancia Contorno Negro: L_min]

    PapelRef --> Michelson[CÁLCULO CONTRASTE MICHELSON]
    TrazoRef --> Michelson

    Michelson --> Formula["C = (L_max - L_min) / (L_max + L_min) >= 0.88"]
    Formula --> Retina[Activación de Células Ganglionares Tipo M en Retina]
    Retina --> Coliculo[Localización Espacial Refleja y Guía Visomotriz]
```

### 2.1. Índice de Contraste de Michelson y Weber
El contraste del contorno impreso se calcula mediante:

$$C_{\text{Michelson}} = \frac{L_{\text{sustrato}} - L_{\text{línea}}}{L_{\text{sustrato}} + L_{\text{línea}}}$$

* **Línea de Referencia Óptima:** Tinta negra carbón mineral de alta densidad óptica ($D_{\max} \ge 1.45 \implies L_{\text{línea}} < 8\text{ cd/m}^2$).
* **Sustrato Blanco Mate:** $L_{\text{sustrato}} \approx 180\text{ cd/m}^2$.
* **Contraste Resultante:**
  $$C_{\text{Michelson}} = \frac{180 - 8}{180 + 8} = \frac{172}{188} \approx 0.915 \quad (91.5\%)$$
* Si una imprenta utiliza líneas grises tramadas ($C_{\text{Michelson}} < 0.60$), el córtex visual infantil pierde precisión de borde, incrementando el error motor en un $+38\%$.

---

## 3. Toxicología Pediátrica y Estándares de Inocuidad Química

Los niños de 2 a 5 años manifiestan de forma ubicua la conducta biológica de exploración oral (*mouthing behavior*): chupar la punta del crayón, morder el lápiz o llevarse los dedos manchados a la boca tras colorear.

```
       Vías de Exposición Infantil a Tóxicos en Material Impreso
                         [ Sustrato / Pigmento ]
                                    │
               ┌────────────────────┴────────────────────┐
               ▼                                         ▼
      Ingesta Oral Accidental                   Contacto Dérmico Continuo
   (Disolución en Ácido Gástrico HCl)       (Absorción Transdérmica / Sudor)
               │                                         │
               ▼                                         ▼
      Límites EN 71-3 (Cat III)                 Regulaciones REACH / CPSIA
      (Plomo, Cadmio, Cromo, Arsénico)         (Ftalatos, Fenoles, HAP)
```

### 3.1. Estándar Europeo EN 71-3 (Seguridad de los Juguetes - Migración de Ciertos Elementos)
El estándar EN 71-3 simula la bioaccesibilidad en el estómago infantil mediante extracción en ácido clorhídrico ($0.07\text{ M HCl}$ a $37^\circ\text{C}$ durante 2 horas). Los límites máximos de migración para **Materiales de Categoría III** (materiales secos, quebradizos, raspables como ceras y tizas) son estrictos:

| Elemento Químico / Metal Pesado | Límite Máximo EN 71-3 (Cat III) | Efecto Toxicológico Infantil |
|---|:---:|---|
| **Plomo ($Pb$)** | $\le 23\text{ mg/kg}$ | Neurotóxico irreversible, reducción de CI, retraso cognitivo |
| **Cadmio ($Cd$)** | $\le 17\text{ mg/kg}$ | Nefrotoxicidad, desmineralización ósea, bioacumulable |
| **Arsénico ($As$)** | $\le 47\text{ mg/kg}$ | Carcinógeno celular, toxicidad mitocondrial |
| **Cromo VI ($Cr^{VI}$)** | $\le 0.053\text{ mg/kg}$ | Altamente mutagénico, dermatitis alérgica severa |
| **Mercurio ($Hg$)** | $\le 94\text{ mg/kg}$ | Daño al sistema nervioso central y cerebelo |
| **Bario ($Ba$)** | $\le 18,750\text{ mg/kg}$ | Bloqueo de canales de potasio, alteración cardíaca |
| **Aluminio ($Al$)** | $\le 70,000\text{ mg/kg}$ | Neurotoxicidad acumulativa |

### 3.2. Estándar Estadounidense ASTM D-4236 (LHAMA) y Sello AP
En Estados Unidos, la Ley de Etiquetado de Materiales de Arte Peligrosos (LHAMA / ASTM D-4236) exige que un toxicólogo certificado por la junta médica audite cada formulación de pigmento antes de otorgar el sello **AP (Approved Product)** de la ACMI, certificando la ausencia de peligros crónicos o agudos.

### 3.3. Tintas Gráficas Vegetales de Inocuidad Pediátrica
Para cuadernillos y láminas infantiles de alta seguridad biológica se especifica el uso preferente de **tintas litográficas base aceite vegetal (soja/linaza)** libres de aceites minerales aromáticos (MOSH/MOAH) y secantes de cobalto, garantizando que el papel impreso sea inocuo ante la masticación y el contacto dérmico infantil.

