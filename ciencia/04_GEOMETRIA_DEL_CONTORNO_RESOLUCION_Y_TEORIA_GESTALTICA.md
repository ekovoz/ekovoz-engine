# VOLUMEN 04: GEOMETRÍA DEL CONTORNO, RESOLUCIÓN Y TEORÍA GESTÁLTICA
## Grafos Planares Topológicamente Cerrados, Resolución de Impresión Vectorial (DPI/LPI), Densidad Óptica y Leyes de la Gestalt Infantil

**Ubicación:** `ciencia\04_GEOMETRIA_DEL_CONTORNO_RESOLUCION_Y_TEORIA_GESTALTICA.md`  
**Estatus:** Edición Canónica Unificada (Geometría Computacional y Percepción Visual)  
**Propósito:** Modelar la estructura geométrica y matemática de la línea impresa en láminas para colorear: formulación de grafos planares cerrados, resolución de tramado para evitar halos difusos, densidad óptica $D_{\max}$ y la aplicación rigurosa de las leyes de la Gestalt en la cognición visual infantil.

---

## 1. Topología del Contorno: La Lámina como Grafo Planar Cerrado

Desde la perspectiva de la geometría computacional y la neuropsicología, una lámina para colorear no es una colección arbitraria de trazos, sino una **incrustación de un grafo planar conexo $\mathcal{G} = (V, E)$ en el plano euclidiano $\mathbb{R}^2$**:

$$\mathcal{G} = (V, E) \hookrightarrow \mathbb{R}^2$$

Donde $V$ es el conjunto de vértices (intersecciones de líneas), $E$ es el conjunto de aristas (curvas de contorno vectoriales) y $F$ es el conjunto de caras o cavidades que el niño debe rellenar.

```
                  Topología Planar de Euler en Lámina de Colorear
                           (V_1) •──────────────• (V_2)
                                 │              │
                                 │   Cara f_1   │  (Área para colorear)
                                 │   (Cerrada)  │
                           (V_4) •──────────────• (V_3)
                                 │              │
                                 │   Cara f_2   │
                           (V_5) •──────────────• (V_6)
```

### 1.1. La Relación Polifacética de Euler
Para cualquier lámina plana acotada con $C$ componentes conexas:

$$|V| - |E| + |F| = 1 + C$$

### 1.2. El Teorema del Cierre Topológico Infantil
* **Condición de Contorno Hermético:** Cada cara colorable $f_k \in F$ debe estar delimitada por un **ciclo simple cerrado de Jordan**:
  $$\partial f_k = \sum_{j=1}^m e_j, \quad \oint_{\partial f_k} ds = \text{Trayectoria Continua Cerrada}$$
* **La Patología de la Brecha Abierta ($\epsilon$-Gap):** Si un ilustrador deja una arista discontinua con una brecha física $\Delta s > 1.2\text{ mm}$ (por "estilo artístico" desvanecido), el cerebro del niño preescolar no logra activar el cierre gestáltico automático. La región se fusiona topológicamente con el fondo, generando incertidumbre perceptiva: el niño no sabe dónde detener el crayón y el color "se fuga" al exterior.

---

## 2. Resolución de Impresión: Anti-Aliasing vs. Borde Vectorial Puro

```mermaid
graph TD
    Origen[Arte Vectorial SVG / EPS] --> Rip[Procesador Rasterizador RIP]
    Rip --> BajaRes[Raster a 150 DPI: Halos Grises Escalonados]
    Rip --> AltaRes[Raster Puro a 300-600 DPI: Umbral Binario]

    BajaRes --> OjoNino1[Pérdida de Borde: Inhibición Retiniana Disminuida]
    AltaRes --> OjoNino2[Gradiente de Luminancia Abrupto: Máxima Salencia Visomotriz]
```

### 2.1. El Peligro del Halado Gris (Anti-Aliasing Fringing)
Cuando una imagen se rasteriza a baja resolución ($< 200\text{ DPI}$) o se comprime con algoritmos lossy (JPEG), los algoritmos de suavizado introducen píxeles intermedios grises en los bordes de la línea negra.
* **Efecto Fisiológico:** Las células ganglionares retinianas sensibles a contraste de borde (*On-Center / Off-Surround*) dependen de un escalón de luminancia escalonado abrupto ($\frac{\partial L}{\partial x} \to \infty$).
* Si el borde es un gradiente difuso de $0.4\text{ mm}$ de ancho con valores de gris, el sistema de retroalimentación visomotora del niño no puede fijar la coordenada espacial de frenado, duplicando la tasa de desborde involuntario.
* **Estándar Canónico de Exportación:** Todas las placas de línea se exportan como **gráficos de línea pura monocromática de 1-bit a $\ge 600\text{ DPI}$ o vectores puros SVG/PDF**, garantizando densidad óptica de negro sólido:
  $$D_{\max} = \log_{10}\left(\frac{1}{R_{\text{tinta}}}\right) \ge 1.45$$

---

## 3. Leyes de la Gestalt Aplicadas a la Ilustración Infantil

```
   1. Cierre (Closure)        2. Proximidad               3. Figura-Fondo
      ┌──────┐                  ●   ●      ●   ●            ██████  ┌──┐
      │  f   │                  ●   ●      ●   ●            ██████  └──┘
      └──────┘                                              (Contraste Puro)
   (Sin fugas topológicas)   (Agrupación clara de partes)   (Héroe vs. Paisaje)
```

### 3.1. Ley de la Buena Continuidad (*Gesetz der guten Fortsetzung*)
Las líneas de la composición que definen extremidades, ropas y objetos principales deben seguir trayectorias suaves de curvatura acotada:

$$\kappa(s) = \left\| \frac{d\vec{T}}{ds} \right\| \le \kappa_{\text{max}}$$

Los ángulos agudos no convexos ($< 45^\circ$) en cavidades estrechas son trampas mecánicas donde las puntas de crayones gruesos ($r \approx 2\text{ mm}$) no pueden penetrar, dejando "manchas blancas" inaccesibles que generan frustración estética en el niño.

### 3.2. Segregación Figura-Fondo (Edgar Rubin)
El protagonista o elemento focal de la escena debe estar delimitado por un **trazo de jerarquía primaria** ($\delta_1 \approx 2.0 - 2.5\text{ pt}$), mientras que los elementos de fondo secundario (árboles, nubes, colinas) deben emplear **trazos de jerarquía secundaria** ($\delta_2 \approx 0.8 - 1.2\text{ pt}$).
* Esta modulación jerárquica de líneas resuelve instantáneamente la asignación atencional del sistema visual infantil, permitiendo al niño identificar de un vistazo el orden lógico de coloreado: primero el personaje, luego el entorno.

---

## 4. Frecuencia Espacial Óptima para la Sensibilidad de Contraste Infantil

La función de sensibilidad al contraste (CSF) del ojo infantil madura progresivamente: mientras un adulto alcanza el pico de agudeza a $3 - 5\text{ ciclos/grado}$, un niño de 3 a 5 años tiene su óptimo centrado en **bajas frecuencias espaciales**:

$$f_{\text{óptima}} \approx 0.8 - 2.0\text{ ciclos/grado visual}$$

```mermaid
xychart-beta
    title Función de Sensibilidad al Contraste (CSF) Ojo Infantil vs. Adulto
    x-axis ["0.2 c/deg", "0.5 c/deg", "1.0 c/deg", "2.0 c/deg", "4.0 c/deg", "8.0 c/deg", "16.0 c/deg"]
    y-axis "Sensibilidad de Contraste Relativa" 0 --> 100
    line [25, 60, 95, 80, 45, 15, 2]
    line [10, 40, 75, 98, 90, 65, 30]
```

* **Línea Azul (Niño 3-5 años):** Pico en $1.0\text{ c/deg}$. El niño no percibe con nitidez tramas de micro-líneas apretadas a distancia de trabajo ($25\text{ cm}$).
* **Regla Universal de Espaciamiento:** La distancia euclidiana mínima entre dos contornos paralelos jamás debe ser menor a $d_{\text{min}} \ge 4.0\text{ mm}$ en láminas preescolares, evitando el hacinamiento visual y el colapso de contraste.

