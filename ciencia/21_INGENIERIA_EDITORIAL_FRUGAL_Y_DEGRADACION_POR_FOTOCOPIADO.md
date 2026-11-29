# VOLUMEN 21: INGENIERÍA EDITORIAL FRUGAL Y DEGRADACIÓN POR FOTOCOPIADO
## Física de la Función de Transferencia de Modulación (MTF), Umbralización Electrostática, Resistencia al Rasgado en Papel Bond Fino y Frugalidad Extrema

**Ubicación:** `ciencia\21_INGENIERIA_EDITORIAL_FRUGAL_Y_DEGRADACION_POR_FOTOCOPIADO.md`  
**Estatus:** Edición Canónica Unificada (Ingeniería Editorial Frugal y Física Forense de Impresión)  
**Propósito:** Modelar el comportamiento físico de las láminas para colorear bajo condiciones de pobreza extrema: fotocopiadoras analógicas desgastadas, degradación óptica de $N$-ésima generación, papel bond reciclado ultrafino ($50-60\text{ g/m}^2$) y optimización para el uso de crayones rotos compartidos.

---

## 1. La Realidad Socioeconómica de Campo y la Misión Frugal

Un diseño pedagógico que solo funciona en papel satinado de $160\text{ g/m}^2$ impreso en láser a todo color es un **artefacto clasista y excluyente**.

La inmensa mayoría de las comunidades infantiles del sur global, zonas rurales o iglesias perseguidas subsisten bajo un régimen de escasez absoluta:
* Acceso a una fotocopiadora comunitaria vieja con rodillo sucio y tóner agotado.
* Papel bond económico de periódico o reciclado ($50 - 65\text{ g/m}^2$).
* Tres o cuatro crayones rotos compartidos entre 15 niños.
* Cero presupuesto para encuadernaciones industriales o pegamentos.

```
       ARQUITECTURA VECTORIAL INVARIANTE A LA DEGRADACIÓN
  ┌─────────────────────────────────────┬─────────────────────────────────────┐
  │ PATOLOGÍA EDITORIAL COMERCIAL       │ INGENIERÍA FRUGAL DE PRIMEROS PRINCIPIOS
  ├─────────────────────────────────────┼─────────────────────────────────────┤
  │ Líneas finas < 0.5 pt               │ Trazo estructural >= 0.75 - 1.2 pt; │
  │ Desaparecen en la 2ª fotocopia.     │ Sobrevive a fotocopia de 4ª gen.    │
  ├─────────────────────────────────────┼─────────────────────────────────────┤
  │ Tramas de grises al 20% (Halftone)  │ Cero tramado de puntos;             │
  │ Se convierten en manchas negras.    │ Línea hueca 100% binaria pura.      │
  ├─────────────────────────────────────┼─────────────────────────────────────┤
  │ Plastas negras densas (cielos/ropa) │ Cero plastas; ahorra 70% de tóner   │
  │ Agotan el cartucho y pegan el papel.│ y deja el contorno abierto al niño. │
  └─────────────────────────────────────┴─────────────────────────────────────┘
```

---

## 2. Física Óptica de la Fotocopia: Pérdida de Generación y Función MTF

Cuando un documento original se fotocopia sucesivamente (el maestro fotocopia la copia que le dio otro maestro, copia de $n$-ésima generación), la calidad de imagen decae según la **Función de Transferencia de Modulación (MTF)** del escáner óptico y el tambor fotosensible:

$$\text{MTF}_{\text{total}}(f) = \prod_{k=1}^n \text{MTF}_{\text{óptica}}^{(k)}(f) \cdot \text{MTF}_{\text{tóner}}^{(k)}(f)$$

```
     Respuesta de Modulación MTF
     1.0 ┼───────── Original Digital Vectorial
         │
         │   \
         │     \──── 1ª Generación Fotocopia (Tóner nuevo)
         │       \
         │         \──── 3ª Generación Fotocopia (Tambor desgastado)
     0.0 ┼───────────┴─────────────────────────────► Frecuencia Espacial f
         0           2          4          6 l/mm
                    (Líneas finas se borran)
```

### 2.1. El Colapso de Umbralización Binaria
Las fotocopiadoras analógicas y digitales de bajo costo aplican un umbral duro de binarización (*hard thresholding*):
1. Si un ilustrador coloca sombras en gris tenue ($L > 75\%$), el sensor del escáner lo interpreta como ruido blanco y **lo borra por completo**.
2. Si el ilustrador deja líneas finas de $\delta \le 0.4\text{ pt}$ ($0.14\text{ mm}$), la dispersión óptica del cilindro fotosensible reduce la modulación por debajo del umbral de detección: la línea se rompe en una sucesión de guiones desconectados, **destruyendo el cierre gestáltico de Jordan**.
3. **La Regla de Resistencia al Fotocopiado:** Todo trazo estructural debe tener un ancho mínimo de **$\delta \ge 0.75\text{ pt}$ ($0.26\text{ mm}$)**. A este calibre, la línea mantiene su coherencia topológica continua incluso después de **cuatro ciclos sucesivos de fotocopiado degradado**.

---

## 3. Mecánica de Fractura en Papel Bond Fino ($50 - 65\text{ g/m}^2$)

En papel de bajo gramaje y alto contenido de fibra reciclada corta, la resistencia al desgarro (Ensayo Elmendorf) cae por debajo de $320\text{ mN}$.

```
                 Concentración de Esfuerzos en Esquinas Agudas
                             Tensión σ_0
                                  │
                                  ▼
           ───────────────┐              ┌───────────────
                          │   Radio r    │
                          │   ◄───►      │  σ_max = σ_0 · (1 + 2 · sqrt(a/r))
                          └───\      /───┘
                               \────/
                             Vértice Agudo
                    (Micro-fisura por donde se rasga el papel)
```

* **Vértices Agudos como Concentradores de Esfuerzo:** Si el dibujo incluye cavidades con esquinas punzantes en "V" cerrada, la presión de un crayón infantil concentra la tensión tangencial en el vértice, rasgando la hoja.
* **Geometría de Alivio Mecánico:** Las intersecciones vectoriales se diseñan con **curvas de redondeo sutiles ($r_{\text{filete}} \ge 0.8\text{ mm}$)**, disipando la tensión mecánica y evitando la rotura del papel bajo presión motriz tosca.

---

## 4. Encuadernación de Coste Cero: La Guía de Perforación de 4 mm

Para que una escuela o familia no gaste en grapas ni carpetas de plástico:
* Se imprime en el margen izquierdo exterior una guía milimétrica sutil con dos marcas circulares tenues de $4\text{ mm}$ de diámetro espaciadas a distancia estándar.
* Permite al maestro o madre perforar las 13 hojas del trimestre con un clavo caliente, un punzón o tijeras, y **unirlas con un cordel de cáñamo, hilo de coser doblado o una brizna de pasto seco**.
* El cuadernillo queda consolidado como un códice artesanal noble, duradero y con coste financiero exactamente igual a **cero**.
