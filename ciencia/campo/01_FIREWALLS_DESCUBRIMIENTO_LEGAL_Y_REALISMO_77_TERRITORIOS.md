# 🛡️ Firewalls Nacionales, Descubrimiento Legal del Enlace y Diagnóstico Realista de los `77` Territorios

> **Estudio aplicado bajo:** [`00_PROTOCOLO_INVESTIGACION_CAMPO.md`](./00_PROTOCOLO_INVESTIGACION_CAMPO.md) (`ekovoz-science-audit v2.0` · `Paso 0 + 7 Candados Anti-Ingenuidad`)  
> **SSOT cuantitativo contrastado:** [`MAPA_77_TERRITORIOS.json`](../../obras/biblia/campo/MAPA_77_TERRITORIOS.json) (`schema 2.0.0` · `77` territorios = `R1:19 + R2:16 + R3:32 + R4:1 + R5:9` · `policy_zero_push_zero_vanity=true`)

---

## §1. Paso 0 — Metrología Real: Desarmar la Falacia del Denominador

El mapa de [`MAPA_77_TERRITORIOS.json`](../../obras/biblia/campo/MAPA_77_TERRITORIOS.json) registra estos totales verificados:

| Dimensión | Conteo Exacto | Población Nacional Sumada | Lectura Honesta (qué **no** significa) |
| :--- | :---: | :---: | :--- |
| **Nivel 1 · Abierto** | `35` territorios | `3,484.0M` | No son `3.48B` usuarios sin Biblia; la mayoría urbana (`IN`, `NG`, `KE`, `ID`, `PH`, `MX`, `CO`, `BR/PT`) ya cuenta con YouVersion, apps con audio y editoriales locales. |
| **Nivel 2 · Restringido / Telegram** | `20` territorios | `694.0M` | En países como `EG` (`116.5M`), `UZ` (`36.4M`) o `VN` (`101.0M`), el enlace de alguien desconocido en Telegram suele tratarse como **estafa o *honeypot***, no como recurso confiable. |
| **Nivel 3 · Severo / Diáspora** | `22` territorios | `1,939.9M` | Incluye `CN` (`1,419.3M`), `RU` (`144.8M`), `IR` (`91.6M`), `SD` (`50.4M`), `AF` (`42.6M`), `SA` (`34.0M`), `KP` (`26.5M`). Aquí **`github.io` sufre bloqueo total o parcial**, e imprimir papel en imprentas comerciales conlleva **riesgo físico real**. |
| **Cobertura Lingüística (`T1 / T2 / Puente`)** | `54` `T1` (`35` may. + `19` co-nac.) · `1` `T2` (`RW`) · `22` puente | `403.3M` en los `23` sin `T1` materno | Existen **`63` lenguas maternas faltantes** (`missing_heart_langs_t1`): `8` confirmadas como barrera legal `-ND` en [`open_licensing_targets.json`](../../web/data/open_licensing_targets.json) (`pnb`, `yue`, `wuu`, `arz`, `jav`, `amh`, `pbt`, `sin`) y `55` pendientes de auditoría abierta. |
| **Paridad UI (`24` locales)** | `77 / 77` (`0` huecos) | `36` `native_full` + `8` `native_survival` + `33` `bridge_official` | Corregido el clasificador `ui_coverage_tier` en `schema 2.0.0` (`PK`/`BD` en `native_full`; `MW`/`UG → en` y `BJ → fr` en Fase 2). |

**Identidad metrológica clave:**  
Que un recurso exista en `https://ekovoz.github.io/pdf/<slug>/` (`P_software = 1`) **no implica** accesibilidad humana. La accesibilidad efectiva es una cadena multiplicativa en serie:

$$P_{\text{efec}} = P_{\text{DNS}} \cdot P_{\text{IP/ASN}} \cdot P_{\text{TLS/SNI}} \cdot P_{\text{confianza}} \cdot P_{\text{lengua}} \cdot P_{\text{seguridad\_impresión}}$$

Basta que uno solo de los factores sea $0$ (por bloqueo de red, falta de confianza o registro escrito ilegible para el usuario) para que toda la cadena colapse a $0$.

---

## §2. Cómo Opera un Firewall Frente al Link de Ekovoz (`ekovoz.github.io`)

La arquitectura de publicación actual descansa en **un único origen técnico**: GitHub Pages (`ekovoz.github.io`, servido detrás de la CDN de Fastly). A partir de la literatura empírica de medición de censura en Internet, así es exactamente como interceptan los firewalls nacionales un enlace HTTPS hacia `ekovoz.github.io`:

| Capa del Firewall | Qué Inspecciona / Bloquea | Qué Pasa con `https://ekovoz.github.io/...` | Evidencia Peer-Reviewed Verificada |
| :--- | :--- | :--- | :--- |
| **1. Envenenamiento / Intercepción DNS** | Consultas UDP/53 en texto claro pidiendo `ekovoz.github.io` o `github.io`. | Si un usuario sin DoH/DoT escribe el link, el ISP devuelve una IP falsa o `NXDOMAIN` antes siquiera de abrir TCP. Además, **las variaciones entre ISPs dentro de un mismo país** alteran qué queda bloqueado y qué pasa (*Censored Planet*). | **Hoang et al. (2021)**, *Measuring China's DNS Censorship*, DOI `10.48550/arxiv.2106.02167` (`101` citas) · **Sundara Raman et al. / Censored Planet (ACM CCS 2020)**, DOI `10.1145/3372297.3417883` (`131` citas, FWCI `2.50`) |
| **2. Inspección TLS SNI en texto claro** | Aunque HTTPS cifra la URL específica (`/pdf/fa/` vs. `/`), el campo **`SNI` (*Server Name Indication*)** del `ClientHello` viaja sin cifrar indicando `ekovoz.github.io` y la firma del handshake. | El firewall **sí distingue** `ekovoz.github.io` de cualquier otro sitio hospedado en Fastly, y puede inyectar `TCP RST` o descartar paquetes por dominio exacto sin bloquear el resto de GitHub. | **Frolov & Wustrow (NDSS 2019)**, *The use of TLS in Censorship Circumvention*, DOI `10.14722/ndss.2019.23511` (`119` citas, FWCI `2.86`) · **Trevisan et al. (IEEE Access 2022)**, DOI `10.1109/access.2022.3191431` (`29` citas) |
| **3. Bloqueo por CDN completa / Subred / *Collateral Damage*** | Algunos estados bloquean prefijos completos de **Fastly CDN / AWS / Cloudflare** o aplican listas blancas estatales (*allowlists*). | En países con bloqueo severo de infraestructura (ej. Turkmenistán estudiado en `ACM WWW 2023`), no importa si el dominio es nuevo o bíblico o neutro: **toda la subred de CDN es inalcanzable**. Por el contrario, cuando los desarrolladores locales dependen de `github.io`, el **costo de daño colateral** frena bloqueos totales frecuentes (*Tschantz 2016*). | **Nourin et al. (ACM WWW 2023)**, *Measuring and Evading Turkmenistan's Internet Censorship*, DOI `10.1145/3543507.3583189` (`36` citas, FWCI `1.85`) · **Tschantz et al. (PoPETs 2016)**, DOI `10.1515/popets-2016-0028` (`80` citas, FWCI `2.72`) |
| **4. TLS Encrypted Client Hello (`ECH`, RFC 9849)** | Cifra el `SNI` dentro del `ClientHello` bajo la llave pública HTTPS del borde CDN (`Cloudflare` / soporte estándar). | **GitHub Pages (`*.github.io`) no resuelve por sí solo DNS cifrado ni garantiza ECH uniforme bajo subdominio compartido** frente a un dominio propio tras CDN moderna; además, ciertos firewalls estatales bloquean directamente flujos ECH desconocidos o puertos DoH/DoT. | **Rescorla et al. (RFC 9849, 2026)**, *TLS Encrypted Client Hello*, DOI `10.17487/rfc9849` (`65` citas) · **Hoang / arXiv 2021** (`10.48550/arxiv.2107.04436`, Encrypted DNS adoption, `51` citas) |
| **5. Cambios dinámicos y asimetría de enrutamiento** | La censura no es binaria ni fija en el tiempo: cambia por ruta BGP, eventos políticos y proveedor local. | Etiquetar un país entero de los `77` como "abierto" o "cerrado" de memoria produce errores graves (`NDSS 2024`, `CCS 2024`). Solo las **mediciones longitudinales reales** (OONI Explorer / Censored Planet) dicen si `ekovoz.github.io` abre hoy en cada país. | **NDSS 2024**, DOI `10.14722/ndss.2024.23409` (`11` citas) · **ACM CCS 2024**, DOI `10.1145/3658644.3670336` (`11` citas) |

### Implicación directa para Ekovoz
* **En un navegador estándar dentro de Nivel 1 y parte de Nivel 2:** `https://ekovoz.github.io/pdf/<slug>/` abre directo y rápido (`~5.6 KB` por portal + `.ekpack` de `~0.4–1.2 MB`).
* **En países que bloquean `*.github.io` o subredes CDN:** depender de `ekovoz.github.io` como punto único falla en la capa DNS/SNI **antes de entregar una sola palabra**.
* **Por qué Ekovoz tiene una ventaja natural post-contacto:** a diferencia de una app conectada en la nube, **el enlace de Ekovoz solo se necesita una vez (*bootstrap*)**. En cuanto alguien con acceso legítimo descarga el `.ekpack` o el PDF modular por tandas (o un lector HTML autocontenido), la Biblia pasa a vivir offline, imprimible y compartible localmente sin depender jamás de volver a cruzar el firewall.

---

## §3. Cómo Hacer Que Alguien Conozca el Enlace de Forma 100% Legal (`4` Carriles Realistas)

La única estrategia sostenible para `1` operador a `$0/mes` es reemplazar el *push* manual sobre `77` países por **infraestructura *pull* legítima**, donde quien ya busca o sirve en su comunidad **encuentra, verifica y adopta** el enlace por iniciativa propia:

### Carril L1 · Descubrimiento Orgánico Multilingüe (*Search Pull* Directo)
Cuando un creyente, estudiante o maestro busca en su idioma *"Biblia en PDF gratis para imprimir"* o *"Génesis 1 PDF suajili / birmano / nepalí"*, los buscadores estándar (`Google`, `Bing`, `Yandex`) son la puerta de entrada legal más limpia del mundo.
* **Hallazgo crítico real en el código actual (auditoría de hoy):** aunque acabamos de localizar los botones y textos visibles de los `263` portales en [web/pdf/](../../web/pdf/), sus etiquetas **`<title>` y `<meta name="description">` siguen en inglés genérico** (`"Biblia / Holy Bible PDF ... Read and print PDF stages offline at zero cost"`). En `ar`, `fa`, `ur`, `bn`, `id`, `mya`, `vie`, `sw`, `hau`, `ru` o `fr`, nadie busca en su lengua materna usando la frase `"Read and print PDF stages offline"`.
* **Palanca realista:** localizar `<title>`, `<meta description>` y palabras clave naturales de búsqueda de impresión en `seo_landings_i18n.rs` **multiplica la descubribilidad orgánica 100% legal sin gastar \$1 ni violar ninguna frontera.**

### Carril L2 · Directorios Abiertos, Repositorios Cívicos y Bibliotecas Lingüísticas (*Backlinks Legítimos*)
En lugar de "enviar links en frío", se registra el recurso abierto (`CC0` / `CC-BY-SA`, código fuente auditable, sin rastreadores) en espacios públicos que ya indexan recursos gratuitos para iglesias, lingüistas y educación:
1. Catálogos y repositorios de **Biblias abiertas / Digital Commons / Internet Archive / GitHub Topics** (`open-bible`, `offline-first`, `typography`, lenguas minoritarias).
2. Instituciones de alfabetización, seminarios teológicos regionales, traductores de campo y organizaciones lingüísticas (`eBible`, comunidades `USFM`, proyectos académicos de documentación de lenguas) que ya tienen audiencia orgánica buscando versiones imprimibles sin restricciones `-NC/-ND`.

### Carril L3 · Difusión Translocal y Redes de Diáspora Legales (*Pull* por Grafo de Confianza)
La literatura empírica sobre innovación frugal (`Hossain 2020`, DOI `10.1016/j.jclepro.2020.121456`, `257` citas, FWCI `17.35`), difusión translocal (`Loorbach et al. 2020`, DOI `10.1016/j.eist.2020.01.009`, `414` citas, FWCI `14.29`), grafos egocéntricos en redes sociales (`Arnaboldi et al. 2017`, DOI `10.1016/j.osnem.2017.04.001`, `140` citas) y redes de diáspora (`Mayer et al. 2015`, DOI `10.15678/eber.2015.030306`, FWCI `13.66`; `Harima 2017`, DOI `10.1007/s11575-017-0336-9`; `Lodigiani 2009`, DOI `10.3917/ecoi.115.0043`) converge en **3 reglas operativas**:
1. **Los lazos débiles informan, pero solo los lazos fuertes (*trusted ties*) producen adopción en entornos de alto riesgo o bajos recursos.** Un mensaje enviado desde el extranjero por un extraño no supera el filtro de confianza; un enlace o archivo compartido por **iglesias de la propia diáspora en país abierto** (p. ej. comunidades persas, birmanas, somalíes, eritreas o árabes en Europa, Norteamérica, Asia Pacífico o países vecinos abiertos) hacia sus propios familiares sí lleva confianza preestablecida.
2. **Modelo "B2I" (*Build to Intermediaries*), no "1 a 6 mil millones":** Ekovoz no debe intentar convencer al lector final en 77 idiomas que no habla; debe servir de **caja de herramientas gratuita de impresión e interlineal** para quienes ya acompañan esas comunidades (diáspora, pastores bilingües, imprentas comunitarias, traductores).
3. **Test Post-Retiro (`Paso 3`):** todo el embudo (*búsqueda orgánica CLIR → vista previa OpenGraph 3s → descarga/lectura o PDF listo para papelería*) debe operar **zero-touch**, sin intervención humana ni cacería manual de intermediarios.

### Carril L4 · Redundancia de Dominio Estático Legítimo (cuando `*.github.io` falla por CDN)
Cuando la medición empírica (`OONI Explorer`) muestre que `github.io` está bloqueado en países específicos pero la web HTTPS general sigue abierta:
* Servir un **espejo estático legítimo adicional** bajo un dominio neutro propio (o CDN con `TLS ECH`, `RFC 9849`), siempre público, auditable y en estricto cumplimiento legal.
* Mantener la exportación **autocontenida de un solo paso** (*un visitante legal con acceso abierto descarga el `.ekpack` o los PDFs por tandas de `12/25/50` hojas*), evitando obligar al usuario final en zona sensible a volver repetidamente a un dominio extranjero cada vez que lee.

---

## §4. Escenario D ($\Delta W < 0$), Cerca de Chesterton y Límites Realistas (`Paso 5 y 6`)

### Dónde los incumbentes ya ganan (Cerca de Chesterton)
* **Lectura en pantalla en Nivel 1–2 (`MX`, `CO`, `KE`, `NG`, `PH`, `IN`, `ID` urbanos):** `YouVersion` y `Bible.is` tienen decenas de idiomas con **audio sincronizado** (esencial en contextos de baja alfabetización) y apps nativas pulidas. Ekovoz **no debe competir ahí**.
* **Asimetría real e irreplicable de Ekovoz:**
  1. **Impresión comunitaria frugal (`0-NC/0-ND`) en tandas de `12/25/50` hojas (`Simplex` + `7 pt` 3 cols + supervivencia a `3ª` fotocopia):** puedes descargar, dividir, fotocopiar en papel de `60 g/m²` y coser una porción bíblica completa en menos de `5` minutos sin pedir permiso legal ni pagar regalías.
  2. **Peso extremo (`< 1.5 MB` por Biblia completa offline `.ekpack`) con cero telemetría:** cabe donde una app de `80 MB` ni instala ni se descarga en red 2G/prepaid.
  3. **Soberanía de Taller para lenguas sin cobertura `0-NC/0-ND`** (cuando realmente exista un hablante/traductor nativo involucrado).

### Escenario D — Cómo podríamos hacer daño neto si no somos realistas
1. **Riesgo físico por impresión o historial (`Acceso 3`):** recomendar "ve a un cibercafé a imprimir el PDF" o "comparte este link sin verificar riesgo local" en estados donde la distribución bíblica está criminalizada puede poner en peligro la libertad o vida de las personas locales. **Límite duro:** Ekovoz **nunca** ejecuta alcance directo (*push*) sobre los `22` territorios de Nivel 3 ni solicita confirmaciones con identidad desde allí.
2. **Desperdicio fatal del tiempo del operador (`INV-CAM-02`):** intentar gestionar `77` frentes en paralelo desde la computadora sin usuarios reales validados conduce al agotamiento (*burnout*) con impacto real igual a `0`.
3. **Ilusión de "cobertura" por puentes poco leídos (`Paso 1` · Diglosia):** asumir que alguien rural en Burkina Faso (`BF`), Níger rural (`NE`), Egipto (`EG`) o Tayikistán (`TJ`) leerá un texto largo en francés administrativo, ruso o árabe clásico sin haberlo validado con lectores reales locales.

---

## §5. Carriles de Verdad, Evidencia OONI Medida y Gatillos (`Paso 7`)

| Ítem | Clasificación Epistémica | Estado Medido Actual | Acción Concreta / Gatillo `t0 → t1` |
| :--- | :--- | :---: | :--- |
| **Accesibilidad pública medida en OONI (`42` territorios `R3–R5`)** | Evidencia empírica pasiva ([`ooni_github_io_snapshot.json`](../../obras/biblia/campo/ooni_github_io_snapshot.json)) | `ok=29 · parcial_isp=2 (CN, SY) · blocked=0 · no_sample=11` (`github.io` directo + proxy `github.com`, 90 días) | Condicionar cualquier dominio propio/espejo Cloudflare Pages (`TLS ECH`) únicamente si OONI + Google Search Console muestran bloqueo o demanda real insatisfecha. |
| **SEO nativo `3 s` + `MW/UG/BJ` en `263` portales `/pdf/<slug>/`** | Ruta crítica Fase 2 | `9/77` listos en corte base (`en`) | Localizar `<title>`, `<meta description>`, `og:*` y `JSON-LD` (`CLIR L1+L2`), corregir `nya/lug → en`, habilitar flujo de papelería *Simplex* y par bilingüe `?bridge=`. |
| **Regla anti-vanidad (`zero-push` + cero exposición)** | Regla operativa dura (`Identidad`) | `policy_zero_push_zero_vanity = true` | Cero cacería de usuarios, cero métricas de alcance manual, y sensor pasivo agregado (`Search Console` / `Bing`) sin cookies ni scripts. |
| **Auditoría `63` lenguas faltantes (`missing_heart_langs_t1`)** | Clasificación automatizada | `8` barreras `-ND` identificadas en Top-10; `55` por auditar contra fuentes abiertas | Reutilizar [`sync_mapa_77.mjs`](../../scripts/sync_mapa_77.mjs) en cada actualización del registro abierto (`0-NC/0-ND`). |
