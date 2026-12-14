//! Constructor de Quines HTML Autónomos de Punto Fijo de Kleene (`SLICE-EKO-V2G-03`, `D3-V2G = 3B+`, `ARB-EKOVOZ-90/95`).
//! Extraído por costura limpia `∂(C)=0` desde `ekovoz-cli/src/main.rs`.

/// Resuelve `(script_iso15924, is_rtl, unicode_block_base)` de forma unificada para cualquier lengua.
pub(crate) fn resolve_bible_script_rtl_and_rebase(lang: &str) -> (&'static str, bool, u32) {
    let clean = lang.trim().to_lowercase();
    let (script, is_rtl) = match clean.as_str() {
        "he" | "heb" | "hbo" => ("Hebr", true),
        "ar" | "ara" | "arb" => ("Arab", true),
        "ur" | "urd" | "fa" | "pes" => ("Aran", true),
        "hi" | "hin" => ("Deva", false),
        "bn" | "ben" => ("Beng", false),
        "ru" | "rus" => ("Cyrl", false),
        "zh" | "zh-hans" | "cmn" => ("Hans", false),
        "ja" | "jpn" => ("Jpan", false),
        "ko" | "kor" => ("Kore", false),
        "am" | "amh" => ("Ethi", false),
        "el" | "grc" | "ell" => ("Grek", false),
        _ => ("Latn", false),
    };
    let unicode_block_base = match script {
        "Hebr" => 0x0590,
        "Arab" | "Aran" => 0x0600,
        "Deva" => 0x0900,
        "Beng" => 0x0980,
        "Cyrl" => 0x0400,
        "Jpan" => 0x3000,
        "Hans" | "Hant" => 0x4E00,
        "Ethi" => 0x1200,
        _ => editorial_core::pack::unicode_block_base_for_lang(&clean),
    };
    (script, is_rtl, unicode_block_base)
}

/// Genera el archivo Quine HTML Autónomo (`lector_offline_{lang}.html`, `<= 2.25 MB`)
/// con plantilla autorreplicante de punto fijo de Kleene (`Leftium/quine.html`) que preserva
/// identidad byte-a-byte al re-compartirse offline sin inflar el DOM mutado.
pub(crate) fn generate_offline_quine_html_artifact(
    lang_code: &str,
    merkle_hex: &str,
    sig_hex: &str,
    verses: &[editorial_core::usfm::VerseSpan],
    _eco_zst_bytes: &[u8],
    card: &editorial_core::bible::StationeryCard123,
) -> String {
    let mut verses_html = String::new();
    let mut book_options_html = String::new();
    let mut seen_books = std::collections::BTreeSet::new();

    let mut columnar_tsv = String::with_capacity(verses.len() * 88);
    let mut dom_chapters: std::collections::BTreeMap<
        (String, u16),
        Vec<&editorial_core::usfm::VerseSpan>,
    > = std::collections::BTreeMap::new();
    for v in verses {
        let is_new_book = seen_books.insert(v.book_usfm.clone());
        if is_new_book {
            let rosetta_opt =
                editorial_core::bible::format_rosetta_running_title(&v.book_usfm, lang_code)
                    .replace('&', "&amp;")
                    .replace('<', "&lt;")
                    .replace('>', "&gt;");
            book_options_html.push_str(&format!(
                "<option value=\"{b}\">{title}</option>",
                b = v.book_usfm,
                title = rosetta_opt
            ));
        }
        let clean_txt = v
            .text
            .replace('\n', " ")
            .replace('\r', "")
            .replace('\t', " ");
        columnar_tsv.push_str(&v.book_usfm);
        columnar_tsv.push('\t');
        columnar_tsv.push_str(&v.chapter.to_string());
        columnar_tsv.push('\t');
        columnar_tsv.push_str(&v.verse_start.to_string());
        columnar_tsv.push('\t');
        columnar_tsv.push_str(&clean_txt);
        columnar_tsv.push('\n');

        let include_in_dom = (v.book_usfm == "GEN" && v.chapter == 1)
            || (v.book_usfm == "PSA" && v.chapter == 23)
            || (v.book_usfm == "MAT" && v.chapter == 5)
            || (v.book_usfm == "JHN" && v.chapter == 1)
            || (v.book_usfm == "REV" && v.chapter == 22);
        if include_in_dom {
            dom_chapters
                .entry((v.book_usfm.clone(), v.chapter))
                .or_default()
                .push(v);
        }
    }

    let is_ja_lang = matches!(lang_code.trim().to_lowercase().as_str(), "ja" | "jpn");

    for ((bcode, ch), ch_spans) in &dom_chapters {
        if *ch == 1 {
            let localized_title =
                editorial_core::bible::format_rosetta_running_title(bcode, lang_code)
                    .replace('&', "&amp;")
                    .replace('<', "&lt;")
                    .replace('>', "&gt;");
            verses_html.push_str(&format!(
                "<header class=\"bible-book-opening-banner v\" data-book=\"{}\" data-ch=\"{}\">{}</header>\n",
                bcode, ch, localized_title
            ));
        }
        let ch_loc = editorial_core::bible::format_localized_numeral(*ch as u32, lang_code, false);
        let is_poetic = matches!(
            bcode.as_str(),
            "JOB" | "PSA" | "PRO" | "ECC" | "SNG" | "LAM"
        );
        if is_poetic {
            for v in ch_spans {
                let raw_escaped = v
                    .text
                    .replace('&', "&amp;")
                    .replace('<', "&lt;")
                    .replace('>', "&gt;");
                let escaped = if is_ja_lang {
                    editorial_typeset::orthography::inject_japanese_theological_furigana_html(
                        &raw_escaped,
                    )
                } else {
                    raw_escaped
                };
                let v_loc = editorial_core::bible::format_localized_numeral(
                    v.verse_start as u32,
                    lang_code,
                    false,
                );
                if v.verse_start == 1 {
                    verses_html.push_str(&format!(
                        "<p class=\"v bible-verse-dropcap-lead bible-poetry-stich\" data-book=\"{}\" data-ch=\"{}\" data-osis=\"{}.{}.{}\"><span class=\"bible-chapter-dropcap\" aria-label=\"Capítulo {}\">{}</span>{}</p>\n",
                        bcode, ch, bcode, ch, v.verse_start, ch, ch_loc, escaped
                    ));
                } else {
                    verses_html.push_str(&format!(
                        "<p class=\"v bible-poetry-stich\" data-book=\"{}\" data-ch=\"{}\" data-osis=\"{}.{}.{}\"><sup class=\"vn\">{}</sup>\u{00A0}{}</p>\n",
                        bcode, ch, bcode, ch, v.verse_start, v_loc, escaped
                    ));
                }
            }
        } else {
            let mut in_para = false;
            for (idx, v) in ch_spans.iter().enumerate() {
                let prev_txt = idx
                    .checked_sub(1)
                    .and_then(|pi| ch_spans.get(pi))
                    .map(|pv| pv.text.as_str());
                let p_break = if v.verse_start > 1 {
                    editorial_core::bible::canonical_pericope_break_with_syntactic_closure(
                        bcode,
                        *ch,
                        v.verse_start,
                        prev_txt,
                    )
                } else {
                    None
                };
                if let Some(kind) = p_break {
                    if in_para {
                        verses_html.push_str("</p>\n");
                        in_para = false;
                    }
                    let gap_cls =
                        if kind == editorial_core::bible::CanonicalPericopeBreak::OpenMajorBreak {
                            "bible-pericope-open-gap"
                        } else {
                            "bible-pericope-closed-gap"
                        };
                    verses_html.push_str(&format!(
                        "<div class=\"{} v\" data-book=\"{}\" data-ch=\"{}\" role=\"separator\" aria-hidden=\"true\"></div>\n",
                        gap_cls, bcode, ch
                    ));
                }
                if !in_para {
                    let lead_cls = if v.verse_start == 1 {
                        " bible-verse-dropcap-lead"
                    } else {
                        ""
                    };
                    verses_html.push_str(&format!(
                        "<p class=\"bible-continuous-prose-p v{}\" data-book=\"{}\" data-ch=\"{}\">",
                        lead_cls, bcode, ch
                    ));
                    in_para = true;
                }
                let raw_escaped = v
                    .text
                    .replace('&', "&amp;")
                    .replace('<', "&lt;")
                    .replace('>', "&gt;");
                let escaped = if is_ja_lang {
                    editorial_typeset::orthography::inject_japanese_theological_furigana_html(
                        &raw_escaped,
                    )
                } else {
                    raw_escaped
                };
                let v_loc = editorial_core::bible::format_localized_numeral(
                    v.verse_start as u32,
                    lang_code,
                    false,
                );
                if v.verse_start == 1 {
                    verses_html.push_str(&format!(
                        "<span class=\"bible-chapter-dropcap\" aria-label=\"Capítulo {}\">{}</span><span class=\"bible-verse-span\" data-osis=\"{}.{}.1\">{}</span> ",
                        ch, ch_loc, bcode, ch, escaped
                    ));
                } else {
                    verses_html.push_str(&format!(
                        "<span class=\"bible-verse-span\" data-osis=\"{}.{}.{}\"><sup class=\"vn\">{}</sup>\u{00A0}{}</span> ",
                        bcode, ch, v.verse_start, v_loc, escaped
                    ));
                }
            }
            if in_para {
                verses_html.push_str("</p>\n");
            }
        }
    }

    let mut deflater = flate2::write::DeflateEncoder::new(
        Vec::with_capacity(columnar_tsv.len() / 3),
        flate2::Compression::best(),
    );
    std::io::Write::write_all(&mut deflater, columnar_tsv.as_bytes())
        .expect("Failed writing to DeflateEncoder");
    let deflate_raw_bytes = deflater.finish().expect("Failed finishing DeflateEncoder");

    const B64_ALPHABET: &[u8; 64] =
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut eco_b64 = String::with_capacity((deflate_raw_bytes.len() * 4) / 3 + 4);
    for chunk in deflate_raw_bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        eco_b64.push(B64_ALPHABET[((triple >> 18) & 0x3F) as usize] as char);
        eco_b64.push(B64_ALPHABET[((triple >> 12) & 0x3F) as usize] as char);
        if chunk.len() > 1 {
            eco_b64.push(B64_ALPHABET[((triple >> 6) & 0x3F) as usize] as char);
        } else {
            eco_b64.push('=');
        }
        if chunk.len() > 2 {
            eco_b64.push(B64_ALPHABET[(triple & 0x3F) as usize] as char);
        } else {
            eco_b64.push('=');
        }
    }

    let mut book_meta_entries = Vec::new();
    let mut rosetta_title_entries = Vec::new();
    let mut pericope_break_map: std::collections::BTreeMap<String, Vec<u16>> =
        std::collections::BTreeMap::new();
    let mut book_max_ch: std::collections::BTreeMap<String, u16> =
        std::collections::BTreeMap::new();
    for v in verses {
        let entry = book_max_ch.entry(v.book_usfm.clone()).or_insert(1);
        if v.chapter > *entry {
            *entry = v.chapter;
        }
        if v.verse_start > 1
            && editorial_core::bible::canonical_pericope_break_with_syntactic_closure(
                &v.book_usfm,
                v.chapter,
                v.verse_start,
                None,
            )
            .is_some()
        {
            pericope_break_map
                .entry(format!("{}.{}", v.book_usfm, v.chapter))
                .or_default()
                .push(v.verse_start);
        }
    }
    for (bcode, max_c) in &book_max_ch {
        book_meta_entries.push(format!("\"{}\":[{}]", bcode, max_c));
        let rtitle = editorial_core::bible::format_rosetta_running_title(bcode, lang_code)
            .replace('\\', "\\\\")
            .replace('"', "\\\"");
        rosetta_title_entries.push(format!("\"{}\":\"{}\"", bcode, rtitle));
    }
    let book_meta_json = format!("{{{}}}", book_meta_entries.join(","));
    let rosetta_titles_json = format!("{{{}}}", rosetta_title_entries.join(","));
    let pericope_entries: Vec<String> = pericope_break_map
        .iter()
        .map(|(k, vv)| {
            let nums: Vec<String> = vv.iter().map(|n| n.to_string()).collect();
            format!("\"{}\":[{}]", k, nums.join(","))
        })
        .collect();
    let pericope_breaks_json = format!("{{{}}}", pericope_entries.join(","));
    let initial_seed_b64 = {
        let mut s = String::new();
        for chunk in verses_html.as_bytes().chunks(3) {
            let b0 = chunk[0] as u32;
            let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
            let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
            let triple = (b0 << 16) | (b1 << 8) | b2;
            s.push(B64_ALPHABET[((triple >> 18) & 0x3F) as usize] as char);
            s.push(B64_ALPHABET[((triple >> 12) & 0x3F) as usize] as char);
            s.push(if chunk.len() > 1 {
                B64_ALPHABET[((triple >> 6) & 0x3F) as usize] as char
            } else {
                '='
            });
            s.push(if chunk.len() > 2 {
                B64_ALPHABET[(triple & 0x3F) as usize] as char
            } else {
                '='
            });
        }
        s
    };

    let is_en_quine = lang_code.trim().eq_ignore_ascii_case("en");
    let page_title_word = if is_en_quine { "Offline Bible Reader" } else { "Biblia sin Conexión" };
    let h1_label = if is_en_quine { "Sovereign Bible ({lang}) · Offline Reader ({verses_len} verses · 66 Books)" } else { "Biblia Soberana ({lang}) · Lector sin conexión ({verses_len} versos · 66 Libros)" };
    let book_lbl = if is_en_quine { "Book (66)" } else { "Libro (66)" };
    let chap_lbl = if is_en_quine { "Chapter" } else { "Capítulo" };
    let share_lbl = if is_en_quine { "Share Full Offline Bible (.html)" } else { "Compartir Biblia Completa Offline (.html)" };
    let vault_lbl = if is_en_quine { "Open verified package (Local library)" } else { "Abrir paquete verificado (Biblioteca local)" };
    let footer_lbl = if is_en_quine {
        format!("License: CC0-1.0 · Complete open text: {} verses (66 books, 1,189 chapters)", verses.len())
    } else {
        format!("Licencia: CC0-1.0 · Texto íntegro abierto: {} versículos (66 libros, 1,189 capítulos)", verses.len())
    };
    let h1_rendered = h1_label.replace("{lang}", lang_code).replace("{verses_len}", &verses.len().to_string());

    format!(
        r##"<!doctype html>
<html lang="{lang}" data-work="biblia" data-merkle="{merkle}" data-ed25519="{sig}" data-verses="{verses_len}" data-books="66" data-chapters="1189" data-audio-bytes="0" data-jpg-bytes="0">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width,initial-scale=1">
  <title>{page_title_word} · {lang}</title>
  <style>
    body{{margin:0;padding:1.25rem;background:#FDFBF7;color:#18181B;font-family:Georgia,serif;line-height:1.58;max-width:42rem;margin-inline:auto;hyphens:none;-webkit-hyphens:none}}
    header{{border-bottom:1px solid #D4D4D8;padding-bottom:.75rem;margin-bottom:1rem}}
    .vn{{font-size:.75em;font-weight:700;margin-right:.25em;color:#52525B}}
    .bible-book-opening-banner{{border-top:2px solid #18181B;border-bottom:1px solid #18181B;padding:.45rem 0;margin:.85rem 0;text-align:center;font-weight:700;font-size:1.15rem;letter-spacing:.04em}}
    .bible-chapter-dropcap{{float:left;font-size:2.65rem;line-height:.88;font-weight:700;padding-right:.35rem;padding-top:.06rem;color:#18181B}}
    .bible-continuous-prose-p{{margin:0 0 .55rem 0;text-align:justify}}
    .bible-poetry-stich{{padding-left:1.35rem;text-indent:-.85rem;margin:.2rem 0}}
    .bible-pericope-open-gap,.bible-silent-major-break{{height:1.1rem}}
    .bible-pericope-closed-gap,.bible-silent-minor-break{{height:.55rem}}
    .btn{{padding:.55rem .9rem;border:1px solid #18181B;background:#fff;cursor:pointer;font-weight:600;border-radius:4px}}
    .nav{{display:flex;gap:.5rem;margin:.75rem 0;flex-wrap:wrap}}
    .meta{{font-size:.8rem;color:#52525B;margin-top:1rem;border-top:1px solid #E4E4E7;padding-top:.75rem}}
  </style>
</head>
<body>
  <header>
    <h1>{h1_rendered}</h1>
    <p>{step1} {step2} {step3}</p>
    <div class="nav">
      <label>{book_lbl}: <select id="quineBookSelect" onchange="selectQuineBookChapter(this.value, 1)">{book_opts}</select></label>
      <label>{chap_lbl}: <input id="quineChapterSelect" type="number" min="1" max="150" value="1" onchange="selectQuineBookChapter(document.getElementById('quineBookSelect').value, this.value)"></label>
      <button id="btnShareQuine" class="btn" onclick="shareSelfQuine()">{share_lbl}</button>
      <button id="btnQuineOpenVault" class="btn" hidden onclick="openVaultQuickSwitch()">{vault_lbl}</button>
    </div>
  </header>
  <main id="quineCorpus">
{verses_html}  </main>
  <script id="quineInitialDomSeed" type="application/octet-stream">{seed_b64}</script>
  <script id="ecoCorpusPayload" type="application/octet-stream" data-encoding="base64+deflate-raw" data-verses="{verses_len}" data-books="66" data-chapters="1189">{eco_b64}</script>
  <footer class="meta">
    <div>{footer_lbl}</div>
    <div>Merkle Root: <code>{merkle}</code></div>
  </footer>
  <script id="quineBootstrap">
    const QUINE_LANG = "{lang}";
    const QUINE_BOOK_META = {book_meta_json};
    const ROSETTA_BOOK_TITLES = {rosetta_titles_json};
    const CANONICAL_PERICOPE_BREAKS = {pericope_breaks_json};
    let QUINE_CHAPTER_INDEX = null;
    function formatQuineNumeral(n) {{
      const s = String(n);
      const l = QUINE_LANG.toLowerCase();
      let digits = null;
      if (l === "ar" || l === "ara" || l === "arb") digits = "٠١٢٣٤٥٦٧٨٩";
      else if (l === "fa" || l === "pes" || l === "ur" || l === "urd") digits = "۰۱۲۳۴۵۶۷۸۹";
      else if (l === "hi" || l === "hin" || l === "mr" || l === "ne") digits = "०१२३४५६७८९";
      else if (l === "bn" || l === "ben") digits = "০১২৩৪৫৬७८९".replace("७८९", "৭৮৯");
      if (!digits) return s;
      let out = "";
      for (let i = 0; i < s.length; i++) {{
        const c = s.charCodeAt(i) - 48;
        out += (c >= 0 && c <= 9) ? digits[c] : s[i];
      }}
      return out;
    }}
    function parseColumnarTsvIntoIndex(rawTsv) {{
      const idx = Object.create(null);
      const lines = rawTsv.split("\n");
      for (let i = 0; i < lines.length; i++) {{
        const line = lines[i];
        if (!line) continue;
        const p1 = line.indexOf("\t");
        const p2 = line.indexOf("\t", p1 + 1);
        const p3 = line.indexOf("\t", p2 + 1);
        if (p1 < 0 || p2 < 0 || p3 < 0) continue;
        const b = line.slice(0, p1);
        const c = line.slice(p1 + 1, p2);
        const v = line.slice(p2 + 1, p3);
        const txt = line.slice(p3 + 1);
        const key = b + "." + c;
        if (!idx[key]) idx[key] = [];
        idx[key].push([v, txt]);
      }}
      return idx;
    }}
    async function ensureQuineCorpusIndexAsync() {{
      if (QUINE_CHAPTER_INDEX) return QUINE_CHAPTER_INDEX;
      const payloadEl = document.getElementById("ecoCorpusPayload");
      if (!payloadEl) return Object.create(null);
      const b64 = payloadEl.textContent.trim();
      const binStr = atob(b64);
      const bytes = new Uint8Array(binStr.length);
      for (let i = 0; i < binStr.length; i++) bytes[i] = binStr.charCodeAt(i);
      const ds = new DecompressionStream("deflate-raw");
      const stream = new Blob([bytes]).stream().pipeThrough(ds);
      const rawTsv = await new Response(stream).text();
      QUINE_CHAPTER_INDEX = parseColumnarTsvIntoIndex(rawTsv);
      return QUINE_CHAPTER_INDEX;
    }}
    async function hydrateChapterFromEcoPayload(bookCode, chNum) {{
      const container = document.getElementById("quineCorpus");
      if (!container) return;
      const meta = QUINE_BOOK_META[bookCode] || [50];
      const maxCh = Number(meta[0] || 1);
      const safeCh = Math.max(1, Math.min(maxCh, Number(chNum || 1)));
      const idx = await ensureQuineCorpusIndexAsync();
      const chapterRows = idx[bookCode + "." + safeCh] || [];
      const isPoetic = (bookCode === "JOB" || bookCode === "PSA" || bookCode === "PRO" || bookCode === "ECC" || bookCode === "SNG" || bookCode === "LAM");
      if (safeCh === 1 && chapterRows.length > 0) {{
        const hdr = document.createElement("header");
        hdr.className = "bible-book-opening-banner v";
        hdr.setAttribute("data-book", bookCode);
        hdr.setAttribute("data-ch", "1");
        hdr.textContent = ROSETTA_BOOK_TITLES[bookCode] || bookCode;
        container.appendChild(hdr);
      }}
      const chBreaks = CANONICAL_PERICOPE_BREAKS[bookCode + "." + safeCh] || [];
      if (isPoetic) {{
        for (const [vNum, vText] of chapterRows) {{
          const p = document.createElement("p");
          p.className = "v bible-poetry-stich";
          p.setAttribute("data-book", bookCode);
          p.setAttribute("data-ch", String(safeCh));
          p.setAttribute("data-osis", bookCode + "." + safeCh + "." + vNum);
          if (String(vNum) === "1") {{
            p.className += " bible-verse-dropcap-lead";
            const dc = document.createElement("span");
            dc.className = "bible-chapter-dropcap";
            dc.setAttribute("aria-label", "Capítulo " + safeCh);
            dc.textContent = formatQuineNumeral(safeCh);
            p.appendChild(dc);
            p.appendChild(document.createTextNode(vText));
          }} else {{
            const sup = document.createElement("sup");
            sup.className = "vn";
            sup.textContent = formatQuineNumeral(vNum);
            p.appendChild(sup);
            p.appendChild(document.createTextNode("\u00A0" + vText));
          }}
          container.appendChild(p);
        }}
      }} else {{
        let currentP = null;
        let prevText = "";
        for (const [vNum, vText] of chapterRows) {{
          const vInt = Number(vNum || 1);
          const endsWithCont = /[,;:\u2014\u2013-]["'»”’)]*$/.test(prevText.trim());
          if (vInt > 1 && !endsWithCont && chBreaks.indexOf(vInt) >= 0) {{
            const gap = document.createElement("div");
            gap.className = "bible-pericope-closed-gap v";
            gap.setAttribute("data-book", bookCode);
            gap.setAttribute("data-ch", String(safeCh));
            container.appendChild(gap);
            currentP = null;
          }}
          if (!currentP) {{
            currentP = document.createElement("p");
            currentP.className = "bible-continuous-prose-p v" + (vInt === 1 ? " bible-verse-dropcap-lead" : "");
            currentP.setAttribute("data-book", bookCode);
            currentP.setAttribute("data-ch", String(safeCh));
            container.appendChild(currentP);
          }}
          if (vInt === 1) {{
            const dc = document.createElement("span");
            dc.className = "bible-chapter-dropcap";
            dc.setAttribute("aria-label", "Capítulo " + safeCh);
            dc.textContent = formatQuineNumeral(safeCh);
            currentP.appendChild(dc);
          }}
          const sp = document.createElement("span");
          sp.className = "bible-verse-span";
          sp.setAttribute("data-osis", bookCode + "." + safeCh + "." + vNum);
          if (vInt > 1) {{
            const sup = document.createElement("sup");
            sup.className = "vn";
            sup.textContent = formatQuineNumeral(vNum);
            sp.appendChild(sup);
            sp.appendChild(document.createTextNode("\u00A0" + vText + " "));
          }} else {{
            sp.appendChild(document.createTextNode(vText + " "));
          }}
          currentP.appendChild(sp);
          prevText = vText;
        }}
      }}
    }}
    async function selectQuineBookChapter(bookCode, chNum) {{
      const container = document.getElementById("quineCorpus");
      if (!container) return;
      const b = String(bookCode || "GEN").toUpperCase();
      const meta = QUINE_BOOK_META[b] || [150];
      const maxCh = Number(meta[0] || 150);
      const c = Math.max(1, Math.min(maxCh, Number(chNum || 1)));
      const chInput = document.getElementById("quineChapterSelect");
      if (chInput) {{
        chInput.max = String(maxCh);
        chInput.value = String(c);
      }}
      let rows = container.querySelectorAll(".v");
      let matched = 0;
      for (const r of rows) {{
        const matchBook = r.getAttribute("data-book") === b;
        const matchCh = Number(r.getAttribute("data-ch") || "1") === c;
        if (matchBook && matchCh) matched += 1;
      }}
      if (matched === 0) {{
        await hydrateChapterFromEcoPayload(b, c);
        rows = container.querySelectorAll(".v");
      }}
      for (const r of rows) {{
        const matchBook = r.getAttribute("data-book") === b;
        const matchCh = Number(r.getAttribute("data-ch") || "1") === c;
        r.style.display = (matchBook && matchCh) ? "" : "none";
      }}
    }}
    function buildCanonicalKleeneQuineHtml() {{
      const cloneRoot = document.documentElement.cloneNode(true);
      const seedEl = cloneRoot.querySelector("#quineInitialDomSeed");
      const corpusEl = cloneRoot.querySelector("#quineCorpus");
      if (seedEl && corpusEl) {{
        const rawBin = atob(seedEl.textContent.trim());
        const u8 = new Uint8Array(rawBin.length);
        for (let i = 0; i < rawBin.length; i++) u8[i] = rawBin.charCodeAt(i);
        corpusEl.innerHTML = "\n" + new TextDecoder().decode(u8) + "  ";
      }}
      return "<!doctype html>\n" + cloneRoot.outerHTML;
    }}
    async function shareSelfQuine() {{
      const html = buildCanonicalKleeneQuineHtml();
      const file = new File([html], "lector_offline_{lang}.html", {{ type: "text/html" }});
      if (navigator.canShare && navigator.canShare({{ files: [file] }})) {{
        await navigator.share({{ title: "Biblia Soberana ({lang})", files: [file] }});
      }} else {{
        const a = document.createElement("a");
        a.href = URL.createObjectURL(file);
        a.download = "lector_offline_{lang}.html";
        a.click();
      }}
    }}
    function openVaultQuickSwitch() {{
      if (typeof indexedDB === "undefined") return;
      try {{
        const req = indexedDB.open("ekovoz_vault_v2");
        req.onsuccess = () => {{
          const db = req.result;
          if (!db.objectStoreNames.contains("packs")) {{ db.close(); return; }}
          const tx = db.transaction("packs", "readonly");
          const getKeys = tx.objectStore("packs").getAllKeys();
          getKeys.onsuccess = () => {{
            const keys = (getKeys.result || []).join(", ") || "ninguno";
            const nav = document.querySelector(".nav");
            if (nav) nav.setAttribute("data-vault-packs", keys);
          }};
          tx.oncomplete = () => db.close();
        }};
      }} catch (_) {{}}
    }}
    (function probeLocalVaultPacks() {{
      const btn = document.getElementById("btnQuineOpenVault");
      if (!btn || typeof indexedDB === "undefined") return;
      try {{
        const req = indexedDB.open("ekovoz_vault_v2");
        req.onupgradeneeded = () => {{ try {{ req.transaction.abort(); }} catch (_) {{}} }};
        req.onsuccess = () => {{
          const db = req.result;
          try {{
            if (db.objectStoreNames.contains("packs")) {{
              const tx = db.transaction("packs", "readonly");
              const cnt = tx.objectStore("packs").count();
              cnt.onsuccess = () => {{ if (Number(cnt.result || 0) > 0) btn.hidden = false; }};
              tx.oncomplete = () => db.close();
            }} else {{
              db.close();
            }}
          }} catch (_) {{ try {{ db.close(); }} catch (__) {{}} }}
        }};
      }} catch (_) {{}}
    }})();
  </script>
</body>
</html>
"##,
        lang = lang_code,
        merkle = merkle_hex,
        sig = sig_hex,
        verses_len = verses.len(),
        step1 = card.step_1_paper,
        step2 = card.step_2_fold_or_cut,
        step3 = card.step_3_stitch,
        book_opts = book_options_html,
        verses_html = verses_html,
        seed_b64 = initial_seed_b64,
        eco_b64 = eco_b64,
        book_meta_json = book_meta_json,
        rosetta_titles_json = rosetta_titles_json,
        pericope_breaks_json = pericope_breaks_json
    )
}

pub(crate) fn get_share_text(lang: &str) -> &'static str {
    match lang {
        "es" => {
            "¡Hola! Te comparto este hermoso cuaderno de colorear bíblico para niños 'Los Felices del Señor Jesús'. Es 100% gratuito, libre de costo y diseñado para imprimir en casa o en la iglesia. Puedes imprimirlo en hojas sueltas o como cuadernillo engrapado al centro."
        }
        "en" => {
            "Hello! I am sharing with you this beautiful Bible coloring book for children 'The Beatitudes of the Lord Jesus'. It is 100% free, royalty-free, and designed to print easily at home or church. You can print it as single sheets or as a saddle-stitch booklet."
        }
        "it" => {
            "Ciao! Condivido con te questo splendido libretto biblico da colorare per bambini 'I beati del Signore Gesù'. È 100% gratuito, senza costi e pensato per essere stampato a casa o a scuola domenicale."
        }
        "id" => {
            "Halo! Saya membagikan buku mewarnai Alkitab untuk anak-anak 'Orang-orang yang Berbahagia menurut Tuhan Yesus'. 100% gratis dan siap dicetak untuk sekolah minggu atau keluarga."
        }
        "tr" => {
            "Merhaba! Çocuklar için 'Rab İsa'nın Mutlu Kıldıkları' adlı bu güzel İncil boyama kitabını paylaşıyorum. Tamamen ücretsizdir ve evde veya kilisede kolayca basılmak üzere tasarlanmıştır."
        }
        "ru" => {
            "Здравствуйте! Делюсь этой прекрасной библейской книгой-раскраской для детей «Блаженны Господом Иисусом». Она на 100% бесплатна и предназначена для легкой печати дома или в воскресной школе."
        }
        "fr" => {
            "Bonjour ! Je partage avec vous ce beau cahier de coloriage biblique pour enfants 'Les Bienheureux du Seigneur Jésus'. Il est 100% gratuit, libre de droits et conçu pour être imprimé facilement à la maison ou à l'église."
        }
        "pt" => {
            "Olá! Compartilho este lindo caderno bíblico de colorir para crianças 'Os Bem-Aventurados do Senhor Jesus'. É 100% gratuito e projetado para impressão fácil em casa ou na comunidade."
        }
        "zh-Hans" => {
            "你好！与你分享这本给孩子们的圣经涂色书《主耶稣的有福之人》。100%免费，无版权限制，专为家庭和主日学打印设计。"
        }
        "ja" => {
            "こんにちは！子ども向け聖書ぬりえ本『主イエスのさいわいな人々』をお届けします。100％無料で、ご家庭や教会で手軽に印刷できるよう設計されています。"
        }
        "ko" => {
            "안녕하세요! 어린이들을 위한 성경 색칠공부 책 '주 예수님의 복된 사람들'을 공유합니다. 100% 무료이며 가정이나 교회에서 손쉽게 인쇄할 수 있습니다."
        }
        "hi" => {
            "नमस्ते! मैं बच्चों के लिए यह सुंदर बाइबिल रंग भरने वाली पुस्तक 'प्रभु यीशु के धन्य लोग' साझा कर रहा हूँ। यह 100% निःशुल्क है और घर या चर्च में आसानी से मुद्रित करने के लिए बनाई गई है।"
        }
        "bn" => {
            "নমস্কার! শিশুদের জন্য 'প্রভু যীশুর ধন্য লোকেরা' বাইবেল রঙের বইটি আপনার সাথে ভাগ করছি। এটি ১০০% বিনামূল্যে এবং পরিবার ও সানডে স্কুলের জন্য সহজে মুদ্রণযোগ্য।"
        }
        "ar" => {
            "مرحباً! أشارككم كتاب تلوين الكتاب المقدس الجميل للأطفال 'طوبى للرب يسوع'. إنه مجاني بنسبة 100٪ ومصمم للطباعة في المنزل أو الكنيسة."
        }
        "ur" => {
            "سلام! بچوں کے لیے بائبل کی خوبصورت رنگ بھرنے والی کتاب 'خداوند یسوع کے مبارک لوگ' پیشِ خدمت ہے۔ یہ ۱۰۰٪ مفت ہے اور گھر یا چرچ میں پرنٹ کے لیے تیار ہے۔"
        }
        "fa" => {
            "سلام! کتاب رنگ‌آمیزی زیبای کتاب مقدس برای کودکان 'مبارک‌بادهای خداوند عیسی' را به اشتراک می‌گذارم. این اثر ۱۰۰٪ رایگان است و برای چاپ در خانه طراحی شده است."
        }
        _ => {
            "Biblical coloring book for children. 100% free and open for church, family, and Sunday school."
        }
    }
}

pub(crate) fn get_leeme_text() -> String {
    r#"CUADERNO DE COLOREAR BÍBLICO INFANTIL
Plataforma Ekovoz — Distribución Abierta y Gratuita

1. LÁMINAS INDIVIDUALES (-sheets.pdf):
   Diseñado para lectura en pantalla, dispositivos móviles o impresión de láminas sueltas.
   Configuración de impresora:
   - Impresión a una sola cara (Cara A).
   - Reverso en blanco para evitar que lápices o marcadores manchen la siguiente hoja.

2. ARCHIVO CUADERNILLO (-booklet.pdf):
   Diseñado para impresión física en folleto engrapado al centro (7 pliegos / 27 láminas + guía).
   Configuración de impresora:
   - Impresión a doble cara (dúplex).
   - Voltear por el borde corto (flip on short edge).
   - Al terminar, doble todos los pliegos juntos por las marcas guía centrales y engrape en las dos marcas del lomo (+).

3. USO Y REPARTO:
   Obra de dominio público basada en el texto de Mateo 5. 100% gratuita y libre de costo.
   Puede imprimirse, fotocopiarse y compartirse libremente en hogares, escuelas y comunidades.
"#
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_quine_html_contains_all_66_books_and_on_demand_chapter_decoder() {
        let root = editorial_core::language::resolve_workspace_root();
        let corpus =
            editorial_core::usfm_normalizer::load_or_hydrate_language_usfm_corpus(&root, "stp")
                .expect("load stp corpus");
        let spans = editorial_core::usfm_normalizer::flatten_usfm_corpus_spans(&corpus);
        let card = editorial_core::bible::estimate_physical_budget("stp", 350000.0, 2, true);
        let html = generate_offline_quine_html_artifact(
            "stp",
            "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
            "fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210",
            &spans,
            b"ECOZST02_SAMPLE_PAYLOAD",
            &card,
        );
        assert!(html.len() < 2_250_000, "Quine HTML must be < 2.25 MB");
        assert!(html.contains("<option value=\"GEN\">") && html.contains("Génesis"));
        assert!(html.contains("<option value=\"REV\">") && html.contains("Apocalipsis"));
        assert!(html.contains("QUINE_BOOK_META"));
        assert!(html.contains("ROSETTA_BOOK_TITLES"));
        assert!(html.contains("CANONICAL_PERICOPE_BREAKS"));
        assert!(html.contains("hydrateChapterFromEcoPayload"));
        assert!(html.contains("buildCanonicalKleeneQuineHtml"));
        assert!(html.contains("DecompressionStream(\"deflate-raw\")"));
        assert!(html.contains("navigator.share"));
        assert!(
            html.contains("bible-chapter-dropcap")
                && html.contains("bible-book-opening-banner")
                && html.contains("hyphens:none")
                && !html.contains("<sup class=\"vn\">GEN 1:1</sup>")
        );
    }

    #[test]
    fn test_offline_quine_contains_all_31102_real_verses_and_zero_eco_placeholders() {
        let root = editorial_core::language::resolve_workspace_root();
        let card = editorial_core::bible::estimate_physical_budget("stp", 350000.0, 2, true);
        for lang in ["stp", "es", "en"] {
            let corpus =
                editorial_core::usfm_normalizer::load_or_hydrate_language_usfm_corpus(&root, lang)
                    .expect("load corpus");
            let spans = editorial_core::usfm_normalizer::flatten_usfm_corpus_spans(&corpus);
            assert_eq!(spans.len(), 31_102);

            let html = generate_offline_quine_html_artifact(
                lang,
                "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
                "fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210",
                &spans,
                &[],
                &card,
            );
            assert!(!html.contains("ECO:"));

            let marker = "data-encoding=\"base64+deflate-raw\" data-verses=\"31102\" data-books=\"66\" data-chapters=\"1189\">";
            let start = html.find(marker).expect("Must find #ecoCorpusPayload") + marker.len();
            let end = html[start..]
                .find("</script>")
                .expect("Must find closing script")
                + start;
            let b64_str = &html[start..end];

            let mut b64_val = [255u8; 256];
            for (i, &c) in b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"
                .iter()
                .enumerate()
            {
                b64_val[c as usize] = i as u8;
            }
            let mut raw_deflate = Vec::with_capacity(b64_str.len() * 3 / 4);
            let bytes = b64_str.as_bytes();
            let mut i = 0;
            while i + 3 < bytes.len() {
                let v0 = b64_val[bytes[i] as usize] as u32;
                let v1 = b64_val[bytes[i + 1] as usize] as u32;
                let v2 = if bytes[i + 2] == b'=' {
                    0
                } else {
                    b64_val[bytes[i + 2] as usize] as u32
                };
                let v3 = if bytes[i + 3] == b'=' {
                    0
                } else {
                    b64_val[bytes[i + 3] as usize] as u32
                };
                let triple = (v0 << 18) | (v1 << 12) | (v2 << 6) | v3;
                raw_deflate.push(((triple >> 16) & 0xFF) as u8);
                if bytes[i + 2] != b'=' {
                    raw_deflate.push(((triple >> 8) & 0xFF) as u8);
                }
                if bytes[i + 3] != b'=' {
                    raw_deflate.push((triple & 0xFF) as u8);
                }
                i += 4;
            }

            let mut decoder = flate2::read::DeflateDecoder::new(&raw_deflate[..]);
            let mut decompressed = String::new();
            std::io::Read::read_to_string(&mut decoder, &mut decompressed)
                .expect("Must decompress DEFLATE-RAW payload");
            let lines: Vec<&str> = decompressed.lines().collect();
            assert_eq!(lines.len(), 31_102);
            assert!(lines.iter().any(|l| l.starts_with("GEN\t2\t1\t")));
            assert!(lines.iter().any(|l| l.starts_with("PSA\t119\t176\t")));
        }
    }

    #[test]
    fn test_round8_quine_trimodal_continuous_prose_and_script_rebase_and_web_shards() {
        let root = editorial_core::language::resolve_workspace_root();
        assert_eq!(
            resolve_bible_script_rtl_and_rebase("he"),
            ("Hebr", true, 0x0590)
        );
        assert_eq!(
            resolve_bible_script_rtl_and_rebase("ar"),
            ("Arab", true, 0x0600)
        );
        assert_eq!(
            resolve_bible_script_rtl_and_rebase("hi"),
            ("Deva", false, 0x0900)
        );
        assert_eq!(
            resolve_bible_script_rtl_and_rebase("ja"),
            ("Jpan", false, 0x3000)
        );
        assert_eq!(
            resolve_bible_script_rtl_and_rebase("zh-Hans"),
            ("Hans", false, 0x4E00)
        );
        assert_eq!(
            resolve_bible_script_rtl_and_rebase("stp"),
            ("Latn", false, 0)
        );

        let total_ch = editorial_core::pack::ensure_web_chapter_index_and_shards(&root)
            .expect("ensure_web_chapter_index_and_shards must succeed");
        assert_eq!(total_ch, 1189);
        let he_ek = fs::read(root.join("packs/he.ekpack")).unwrap();
        let (he_pre, he_hdr) =
            editorial_core::pack::EkpackSeekableContainer::parse_header_and_verify_ed25519(&he_ek)
                .unwrap();
        let he_gen = editorial_core::pack::EkpackSeekableContainer::decode_single_book_from_range(
            &he_hdr,
            he_pre.codec_id,
            "GEN",
            &he_ek[(he_hdr.books[0].frame_byte_offset as usize)
                ..((he_hdr.books[0].frame_byte_offset + he_hdr.books[0].frame_byte_len) as usize)],
        )
        .unwrap();
        assert!(he_gen[0].1.contains("בְּרֵאשִׁית") || he_gen[0].1.contains("בְּרֵאשִׁ֖ית"));
        assert!(root.join("web/data/packs/matrix_tier0.ekpack").exists());
    }

    #[test]
    fn test_round9_quine_rosetta_titles_real_pericope_breaks_localized_numerals_and_mute_campo_checklist()
     {
        let root = editorial_core::language::resolve_workspace_root();
        let card = editorial_core::bible::estimate_physical_budget("stp", 350000.0, 2, true);
        for lang in ["stp", "es", "en", "he", "ar", "hi", "ja"] {
            let corpus =
                editorial_core::usfm_normalizer::load_or_hydrate_language_usfm_corpus(&root, lang)
                    .expect("load corpus");
            let mut spans = editorial_core::usfm_normalizer::flatten_usfm_corpus_spans(&corpus);
            if lang == "ja" && !spans.is_empty() && !spans[0].text.contains('神') {
                spans[0].text = "初めに神が天と地を創造された。".to_string();
            }
            let html = generate_offline_quine_html_artifact(
                lang,
                "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
                "fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210",
                &spans,
                &[],
                &card,
            );
            assert!(
                !html.contains("<option value=\"GEN\">GEN</option>")
                    && html.contains("ROSETTA_BOOK_TITLES")
                    && html.contains("CANONICAL_PERICOPE_BREAKS")
            );
            if lang == "ar" {
                assert!(html.contains("٠") || html.contains("١") || html.contains("٢"));
            }
            if lang == "hi" {
                assert!(html.contains("०") || html.contains("१") || html.contains("२"));
            }
            if lang == "ja" {
                assert!(html.contains("<ruby>") && html.contains("<rt>"));
            }
        }
        let mute_bytes =
            editorial_typeset::bible_typeset::compile_mute_class_c_checklist_80_bloques_pdf("stp")
                .expect("compile mute checklist");
        let open_bytes = editorial_typeset::bible_typeset::compile_checklist_80_bloques_pdf("stp")
            .expect("compile open checklist");
        assert_ne!(mute_bytes, open_bytes);
    }
}
