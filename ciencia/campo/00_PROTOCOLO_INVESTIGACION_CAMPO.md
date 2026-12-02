# 📜 Protocolo de Investigación de Campo, Firewalls y Descubrimiento Legal (`ekovoz/ciencia/campo/`)

> **Identificador Canónico:** `PROT-CIENCIA-EKOVOZ-CAMPO-2026-V1`  
> **Marco Metodológico:** Protocolo de Comprensión Sistémica `v2.0` (`ekovoz-science-audit` · `Paso 0 + 7 Candados Anti-Ingenuidad`)  
> **Objeto de Estudio:** Alcance real del enlace web (`https://ekovoz.github.io/pdf/<slug>/`), interacción empírica con firewalls nacionales (`DNS`/`SNI`/`CDN`), mecanismos 100% legales de descubrimiento (*Search Pull*, directorios abiertos y redes de diáspora) y límites de seguridad para los `77` territorios de [`MAPA_77_TERRITORIOS.json`](../../obras/biblia/campo/MAPA_77_TERRITORIOS.json).  
> **Criterio Legal y de No-Daño:** Ekovoz publica exclusivamente texto bíblico con licencia abierta (`0-NC/0-ND`) en la web abierta (`HTTPS`), sin evasión ilegal, sin telemetría de usuarios ni envío directo no solicitado hacia jurisdicciones con riesgo físico.

---

## 1. Desacople Simétrico: Supuestos Implícitos vs. Preguntas Falsables (`Paso 1`)

| Supuesto Implícito del Modelo Anterior | Pregunta Falsable de Campo | Método de Contrastación |
| :--- | :--- | :--- |
| *"El universo direccionable de los `77` territorios son sus `6,117.9M` de habitantes."* | ¿Cuántos leen activamente la escritura/registro del pack, carecen de Biblia digital/impresa accesible hoy y pueden abrir un enlace HTTPS sin riesgo? | Metrología por capas (`Paso 0`) sobre alfabetización, diglosia, oferta existente (`YouVersion`, `Bible.is`) y censura. |
| *"Publicar `/pdf/<slug>/` en `ekovoz.github.io` equivale a accesibilidad mundial del enlace."* | ¿Qué capas de red (`DNS`, IP/ASN, `TLS SNI`, DPI o bloqueo completo de CDN Fastly/`*.github.io`) filtran el enlace en cada bloque de los `77`? | Literatura empírica (`Censored Planet`, `Frolov 2019`, `Nourin 2023`, `RFC 9849`) + medición pública OONI Explorer (`[TABULAR_PENDIENTE]`). |
| *"La gente conocerá el enlace porque un operador se los envíe manualmente (`push`)."* | ¿Cuántas horas humanas cuesta validar `1` intermediario real y cómo sobrevive la difusión cuando el operador deja de empujar? | Modelos de difusión translocal y redes de diáspora (`Hossain 2020`, `Loorbach 2020`, `Arnaboldi 2017`) + Test Post-Retiro. |
| *"Imprimir cuadernillos 4N desde el enlace es inocuo en cualquier país."* | ¿En qué jurisdicciones el historial DNS/SNI hacia `github.io` o imprimir PDF bíblico en comercios externos introduce riesgo físico ($\Delta W < 0$)? | Escenario D (`Paso 5`) y clasificación estricta por nivel de amenaza (`Acceso 1 / 2 / 3`). |
| *"El calendario devocional VOM (`77` territorios) define dónde Ekovoz aporta más valor."* | ¿Dónde ya existen alternativas más completas (audio + texto en app) vs. dónde Ekovoz tiene ventaja asimétrica (`0-NC/0-ND`, impresión en tandas, talla `< 1.5 MB`)? | Cerca de Chesterton y análisis de sustitutos (`Paso 6`). |

---

## 2. Formalización en el Espacio Vectorial $\mathbb{Z}^9$ (`[L, M, T, Θ, N, I, J, CUR, INF]`)

Para impedir afirmaciones cualitativas vagas, toda variable de distribución se restringe dimensionalmente en $\mathbb{Z}^9$:

<!-- BEGIN_CIENCIA -->
| ID Invariante | Parámetro de Distribución e Infraestructura | Cota / Condición Canónica | Unidad Nativa | Vector $\mathbb{Z}^9$ $[L,M,T,\Theta,N,I,J,CUR,INF]$ | Fuente / Evidencia Empírica |
| :--- | :--- | :---: | :---: | :---: | :--- |
| `INV-CAM-01` | Costo fijo y marginal de servidor en reposo (*Asymptotic Rest*) | $0.00$ | $\text{USD/mes}$ | $[0, 0, -1, 0, 0, 0, 0, 1, 0]$ | `ARB-EKOVOZ-17` / GitHub Pages estático |
| `INV-CAM-02` | Presupuesto humano de validación *push* por territorio ($T_{\text{val}}$) | $\sim 40 - 120$ | $\text{horas/territorio}$ | $[0, 0, 1, 0, 0, 0, 0, 0, 0]$ | Límite operativo de operador único ($77 \times T_{\text{val}}$ inviable en serie) |
| `INV-CAM-03` | Probabilidad efectiva de apertura de enlace (`Ekovoz` end-to-end) | $P_{\text{reach}} = P_{\text{DNS}} \cdot P_{\text{SNI}} \cdot P_{\text{HTTP}} \cdot P_{\text{trust}}$ | Adimensional | $[0, 0, 0, 0, 0, 0, 0, 0, 0]$ | Descomposición en serie (`Censored Planet 2020`, `10.1145/3372297.3417883`) |
| `INV-CAM-04` | Carga útil de entrada web al enlace (`/pdf/<slug>/` HTML estático) | $\le 12$ ($< 6$ típico) | $\text{KB}$ ($\le 9.8 \times 10^4\text{ bits}$) | $[0, 0, 0, 0, 0, 0, 0, 0, 1]$ | Telemetría local `web/pdf/{ar,es,mya,vie,sw}/index.html` |
| `INV-CAM-05` | Bienestar neto contrafactual (Regla de No-Daño · Escenario D) | $\Delta W_{\text{campo}} \ge 0$ | Escalar / Utilidad | $[0, 0, 0, 0, 0, 0, 0, 1, 0]$ | Veto operativo ante riesgo físico en `Acceso 3` |
<!-- END_CIENCIA -->

---

## 3. Protocolo de Búsqueda Ejecutado con `ekovoz-science-audit` (`<= 4` palabras)

En cumplimiento del **Candado 5** (`ciencia-radar`), la base empírica de [`01_FIREWALLS_DESCUBRIMIENTO_LEGAL_Y_REALISMO_77_TERRITORIOS.md`](./01_FIREWALLS_DESCUBRIMIENTO_LEGAL_Y_REALISMO_77_TERRITORIOS.md) se sustenta en consultas ejecutadas directamente con `ciencia.exe search` sobre OpenAlex/Crossref y el registro local soberano:

1. **Vector 1 — Arquitectura de Censura y Firewalls sobre CDN/TLS/DNS:**
   - `"internet censorship github pages"` (`DOI 10.14722/ndss.2019.23511`, `DOI 10.1515/popets-2016-0028`)
   - `"dns sni blocking measurement"` (`DOI 10.48550/arxiv.2106.02167`)
   - `"censored planet ooni measurement"` (`DOI 10.1145/3372297.3417883`, `DOI 10.1145/3543507.3583189`, `DOI 10.14722/ndss.2024.23409`, `DOI 10.1145/3658644.3670336`)
   - `"encrypted client hello sni"` (`DOI 10.17487/rfc9849`, `DOI 10.1109/access.2022.3191431`)
2. **Vector 2 — Adopción Frugal y Difusión Translocal por Redes de Diáspora:**
   - `"diffusion innovations low resource"` (`DOI 10.1016/j.jclepro.2020.121456`, `DOI 10.1016/j.eist.2020.01.009`)
   - `"diaspora trust network diffusion"` (`DOI 10.1016/j.osnem.2017.04.001`, `DOI 10.15678/eber.2015.030306`, `DOI 10.1007/s11575-017-0336-9`, `DOI 10.3917/ecoi.115.0043`)
3. **Vector 3 — Diglosia, Lengua Vehicular y Alfabetización:**
   - `"diglossia literacy vehicular language"` (`DOI 10.1080/0962021960060106`, `DOI 10.1080/14608940120086902`)

---

## 4. Frontera Ética y Legal Innegociable

Todo mecanismo recomendado en este dominio obedece **4 reglas estrictas**:
1. **Legalidad explícita:** únicamente mecanismos estándares de Internet abierta (SEO multilingüe, metadatos `Schema.org`, inclusión en directorios públicos, espejos estáticos legítimos con TLS/ECH estándar y compartición voluntaria *peer-to-peer* por vínculos de confianza existentes).
2. **Cero evasión clandestina automatizada o *spam*:** Ekovoz no realiza *cold-outreach* masivo en jurisdicciones restrictivas ni promueve prácticas que expongan a ciudadanos locales a sanciones penales por tráfico de red o tenencia física.
3. **Soberanía de privacidad (`Cero telemetría`):** ninguna analítica de terceros, *beacons* o rastreadores IP en los portales `/pdf/<slug>/`; quien visita el enlace no deja rastro en infraestructura propia de Ekovoz.
4. **Separación de carril devocional vs. operativo:** orar diariamente por `77` territorios (calendario VOM) $\neq$ asumir obligación ni viabilidad de envío directo uniforme a los `77`.
