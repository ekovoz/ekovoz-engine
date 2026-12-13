//! Módulo WASM C-ABI dedicado para Evangelios V2 con caché de sesión O(N) (`SLICE-EV2E-07`, `D-E09`).
//!
//! Extraído de `typeset_tanda.rs` para desacoplar `LCOM4` y evitar re-renderizado O(N^2) en
//! exportaciones multi-parte: la primera llamada (`part_index == 0` o huella `u64` distinta)
//! compila `render_manual_parts(&req)` una sola vez y guarda las partes en `LAST_EVA_V2_PARTS`;
//! las partes `1..N-1` con la misma huella se sirven en O(1) y liberan el caché al entregarse la última.

use crate::edition_render_spec::EditionRenderSpec;
use crate::evangelios_v2::{EvangeliosManualRequest, GuardaFrontmatterText, render_manual_parts};
use crate::typeset_tanda::{PDF_SESSION_DESC_MAGIC, PdfSessionExportDesc, is_valid_wasm_out_ptr};
use std::sync::Mutex;

#[derive(Debug, Clone)]
struct CachedEvaPart {
    total_pages: usize,
    peak_working_bytes: usize,
    pdf_bytes: Vec<u8>,
}

#[derive(Debug, Clone)]
struct CachedEvaV2Session {
    fingerprint: u64,
    total_parts: u32,
    parts: Vec<CachedEvaPart>,
}

static LAST_EVA_V2_PARTS: Mutex<Option<CachedEvaV2Session>> = Mutex::new(None);
static LAST_EVA_V2_PARTS_COUNT: Mutex<u32> = Mutex::new(0);
static LAST_EVA_V2_ERROR: Mutex<String> = Mutex::new(String::new());

fn set_last_eva_v2_error(msg: impl Into<String>) {
    if let Ok(mut g) = LAST_EVA_V2_ERROR.lock() {
        *g = msg.into();
    }
}

#[cfg(test)]
fn get_last_eva_v2_error_string() -> String {
    LAST_EVA_V2_ERROR.lock().map(|g| g.clone()).unwrap_or_default()
}

#[inline]
fn hash_font_slice(h: &mut u64, bytes: Option<&[u8]>) {
    let Some(buf) = bytes else {
        *h ^= 0x55;
        *h = h.wrapping_mul(0x0000_0100_0000_01b3);
        return;
    };
    for b in (buf.len() as u64).to_le_bytes() {
        *h ^= b as u64;
        *h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    let step = (buf.len() / 64).max(1);
    let mut i = 0usize;
    while i < buf.len() {
        *h ^= buf[i] as u64;
        *h = h.wrapping_mul(0x0000_0100_0000_01b3);
        i = i.saturating_add(step);
    }
    if let Some(&last) = buf.last() {
        *h ^= last as u64;
        *h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
}

#[inline]
fn fnv1a_fingerprint(
    spec_bytes: &[u8],
    payload_bytes: &[u8],
    f1: &[u8],
    f2: Option<&[u8]>,
    veh: Option<&[u8]>,
) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in spec_bytes.iter().chain(payload_bytes.iter()) {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash_font_slice(&mut h, Some(f1));
    hash_font_slice(&mut h, f2);
    hash_font_slice(&mut h, veh);
    h
}

/// Retorna el número de Partes físicas (`1..N`) generadas en la última llamada a
/// `wasm_render_evangelios_v2_manual` (`D54`, cuadernillos `4N <= 16` hojas por Parte).
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn wasm_evangelios_v2_last_parts_count() -> u32 {
    LAST_EVA_V2_PARTS_COUNT.lock().map(|g| *g).unwrap_or(0)
}

/// Libera explícitamente el caché de sesión multi-parte en RAM WASM (pruebas).
#[cfg(test)]
pub(crate) fn clear_evangelios_v2_cache() {
    if let Ok(mut guard) = LAST_EVA_V2_PARTS.lock() {
        *guard = None;
    }
}

pub(crate) fn parse_evangelios_v2_tsv_payload<'a>(
    raw: &str,
    spec: EditionRenderSpec,
    f1: &'a [u8],
    f2: Option<&'a [u8]>,
    veh: Option<&'a [u8]>,
) -> Option<EvangeliosManualRequest<'a>> {
    use crate::evangelios_v2::layout::{EncounterInput, EncounterVerseInput};
    use crate::evangelios_v2::protocol::sanitize_scripture_text;

    let mut lang_code = "es".to_string();
    let mut book_code = "MRK".to_string();
    let mut book_title = "Evangelio".to_string();
    let mut range_subtitle = String::new();
    let mut is_portion = false;
    let mut portion_label = String::new();
    let mut script_explicit = String::new();
    let mut veh_lang_code: Option<String> = None;
    let mut guarda = GuardaFrontmatterText {
        step_label: "?".to_string(),
        retell: "Contar".to_string(),
        shine: "Brilla".to_string(),
        question: "Preguntas".to_string(),
        step: "Obedecer".to_string(),
        is_rtl: false,
    };
    let mut encounters: Vec<EncounterInput> = Vec::new();
    let mut veh_encounters: Vec<EncounterInput> = Vec::new();

    for line in raw.lines() {
        if line.is_empty() {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        match cols.first().copied().unwrap_or("") {
            "META" => {
                if let Some(v) = cols.get(1) { lang_code = sanitize_scripture_text(v); }
                if let Some(v) = cols.get(2) { book_code = sanitize_scripture_text(v); }
                if let Some(v) = cols.get(3) { book_title = sanitize_scripture_text(v); }
                if let Some(v) = cols.get(4) { range_subtitle = sanitize_scripture_text(v); }
                let _legacy_col5 = cols.get(5);
                if let Some(v) = cols.get(6) { is_portion = *v == "1" || *v == "true"; }
                if let Some(v) = cols.get(7) { portion_label = sanitize_scripture_text(v); }
                if let Some(v) = cols.get(8) { script_explicit = sanitize_scripture_text(v); }
                if let Some(v) = cols.get(10) {
                    let s = sanitize_scripture_text(v);
                    if !s.trim().is_empty() {
                        veh_lang_code = Some(s.trim().to_string());
                    }
                }
            }
            "GUARDA" => {
                if let Some(v) = cols.get(1) { guarda.step_label = sanitize_scripture_text(v); }
                if let Some(v) = cols.get(2) { guarda.retell = sanitize_scripture_text(v); }
                if let Some(v) = cols.get(3) { guarda.shine = sanitize_scripture_text(v); }
                if let Some(v) = cols.get(4) { guarda.question = sanitize_scripture_text(v); }
                if let Some(v) = cols.get(5) { guarda.step = sanitize_scripture_text(v); }
                if let Some(v) = cols.get(6) { guarda.is_rtl = *v == "1" || *v == "true"; }
            }
            "ENC" => {
                let target = if cols.get(1).copied() == Some("V") {
                    &mut veh_encounters
                } else {
                    &mut encounters
                };
                target.push(EncounterInput {
                    encounter_id: sanitize_scripture_text(cols.get(2).copied().unwrap_or("")),
                    book: sanitize_scripture_text(cols.get(3).copied().unwrap_or(&book_code)),
                    encounter_in_book: cols.get(4).and_then(|s| s.parse::<u16>().ok()).unwrap_or(1),
                    station: cols.get(5).and_then(|s| s.parse::<u8>().ok()).unwrap_or(1),
                    annual_week: cols.get(6).and_then(|s| s.parse::<u16>().ok()).unwrap_or(1),
                    annual_primary: cols.get(7).copied() != Some("0"),
                    pair_sub: match cols.get(12).copied().map(str::trim) {
                        Some("1") => Some(1),
                        Some("2") => Some(2),
                        _ => None,
                    },
                    symbol_id: sanitize_scripture_text(cols.get(8).copied().unwrap_or("sym-lamp-road")),
                    range_label: sanitize_scripture_text(cols.get(9).copied().unwrap_or("")),
                    echo_label: sanitize_scripture_text(cols.get(10).copied().unwrap_or("")),
                    echo_text: sanitize_scripture_text(cols.get(11).copied().unwrap_or("")),
                    verses: Vec::new(),
                });
            }
            "V" => {
                let target = if cols.get(1).copied() == Some("V") {
                    veh_encounters.last_mut()
                } else {
                    encounters.last_mut()
                };
                if let Some(enc) = target {
                    let chapter = cols.get(2).and_then(|s| s.parse::<u16>().ok()).unwrap_or(1);
                    let verse = cols.get(3).and_then(|s| s.parse::<u16>().ok()).unwrap_or(1);
                    let is_anchor = cols.get(4).copied() == Some("1");
                    let text = sanitize_scripture_text(cols.get(5).copied().unwrap_or(""));
                    enc.verses.push(EncounterVerseInput { chapter, verse, text, is_anchor });
                }
            }
            _ => {}
        }
    }

    if encounters.is_empty() {
        return None;
    }
    // D-F04: `guarda.is_rtl` refleja la dirección del TEXTO de la Guarda (`cols[6]`),
    // sin acoplarse a la dirección del libro (`geom.is_rtl`); aquí solo normalizamos `step_label`.
    if matches!(script_explicit.as_str(), "Arab" | "Aran") {
        if guarda.step_label.is_empty() || guarda.step_label == "?" || guarda.step_label == "Paso" {
            guarda.step_label = "؟".to_string();
        }
    } else if matches!(script_explicit.as_str(), "Hebr" | "Syrc" | "Thaa" | "Nkoo")
        && guarda.step_label == "Paso"
    {
        guarda.step_label = "?".to_string();
    }

    Some(EvangeliosManualRequest {
        lang_code,
        book_code,
        book_title,
        range_subtitle,
        is_portion,
        portion_label,
        spec,
        primary_font_bytes: f1,
        fallback_latin_font_bytes: f2,
        vehicular_font_bytes: veh,
        guarda,
        encounters,
        vehicular_encounters: if veh_encounters.is_empty() { None } else { Some(veh_encounters) },
        vehicular_lang_code: veh_lang_code,
    })
}

fn fetch_cached_or_render_part<F>(
    fingerprint: u64,
    part_index: usize,
    out_cap: usize,
    render_fn: F,
) -> Option<(CachedEvaPart, u32)>
where
    F: FnOnce() -> Result<Vec<CachedEvaPart>, String>,
{
    let mut cache_hit = false;
    {
        let Ok(mut guard) = LAST_EVA_V2_PARTS.lock() else {
            return None;
        };
        if let Some(sess) = guard.as_ref()
            && sess.fingerprint == fingerprint
        {
            cache_hit = true;
        }
        if !cache_hit {
            match render_fn() {
                Ok(parts) => {
                    let total_parts = parts.len() as u32;
                    set_last_eva_v2_error("");
                    *guard = Some(CachedEvaV2Session {
                        fingerprint,
                        total_parts,
                        parts,
                    });
                }
                Err(err_msg) => {
                    set_last_eva_v2_error(err_msg);
                    *guard = None;
                    if let Ok(mut c) = LAST_EVA_V2_PARTS_COUNT.lock() {
                        *c = 0;
                    }
                    return None;
                }
            }
        }
    }

    let Ok(mut guard) = LAST_EVA_V2_PARTS.lock() else {
        return None;
    };
    let sess = guard.as_ref()?;
    let total_parts = sess.total_parts;
    let selected = sess.parts.get(part_index).cloned()?;
    // Preservar el caché en overflow (`len > out_cap`) para que el retry `6 -> 12 MiB` en `part_index == 0` sea O(1).
    if selected.pdf_bytes.len() <= out_cap && part_index + 1 >= total_parts as usize {
        *guard = None;
    }
    Some((selected, total_parts))
}

fn fail_early_eva_v2(msg: &str) -> usize {
    if let Ok(mut g) = LAST_EVA_V2_PARTS_COUNT.lock() {
        *g = 0;
    }
    set_last_eva_v2_error(msg);
    0
}

#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub unsafe extern "C" fn wasm_evangelios_v2_last_error(out_ptr: *mut u8, out_cap: usize) -> usize {
    if !is_valid_wasm_out_ptr(out_ptr) || out_cap == 0 {
        return 0;
    }
    let Ok(msg) = LAST_EVA_V2_ERROR.lock() else {
        return 0;
    };
    let bytes = msg.as_bytes();
    let n = bytes.len().min(out_cap);
    if n > 0 {
        let dst = unsafe { core::slice::from_raw_parts_mut(out_ptr, n) };
        dst.copy_from_slice(&bytes[..n]);
    }
    n
}

/// Renderiza en WASM la misma tubería única de Evangelios V2 (`CLI = WASM`),
/// devolviendo la Parte `part_index` (Libro continuo `1..N` o Cuadernillo `4N <= 16` hojas)
/// con caché O(N) de sesión por huella `u64`.
///
/// # Safety
/// Todos los punteros no nulos deben apuntar a memoria WASM válida dentro de sus longitudes y `out_ptr >= 4096`.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub unsafe extern "C" fn wasm_render_evangelios_v2_manual(
    f1_ptr: *const u8,
    f1_len: usize,
    f2_ptr: *const u8,
    f2_len: usize,
    veh_ptr: *const u8,
    veh_len: usize,
    spec_ptr: *const u8,
    spec_len: usize,
    payload_ptr: *const u8,
    payload_len: usize,
    part_index: u32,
    desc_ptr: *mut PdfSessionExportDesc,
    out_ptr: *mut u8,
    out_cap: usize,
) -> usize {
    if f1_ptr.is_null()
        || f1_len < 64
        || spec_ptr.is_null()
        || spec_len < 16
        || payload_ptr.is_null()
        || payload_len == 0
        || !is_valid_wasm_out_ptr(out_ptr)
        || out_cap == 0
    {
        return fail_early_eva_v2("Parametros/punteros C-ABI Evangelios V2 invalidos");
    }
    let f1 = unsafe { core::slice::from_raw_parts(f1_ptr, f1_len) };
    let f2 = if !f2_ptr.is_null() && f2_len >= 64 {
        Some(unsafe { core::slice::from_raw_parts(f2_ptr, f2_len) })
    } else {
        None
    };
    let veh = if !veh_ptr.is_null() && veh_len >= 64 {
        Some(unsafe { core::slice::from_raw_parts(veh_ptr, veh_len) })
    } else {
        None
    };
    let spec_bytes = unsafe { core::slice::from_raw_parts(spec_ptr, spec_len) };
    let Ok(spec_arr): Result<[u8; 16], _> = spec_bytes[..16].try_into() else {
        return fail_early_eva_v2("Spec ABI Evangelios V2 < 16 bytes");
    };
    let Some(spec) = EditionRenderSpec::from_bytes_16(&spec_arr) else {
        return fail_early_eva_v2("EditionRenderSpec ABI Evangelios V2 invalido");
    };
    let payload_bytes = unsafe { core::slice::from_raw_parts(payload_ptr, payload_len) };
    let Ok(payload_str) = core::str::from_utf8(payload_bytes) else {
        return fail_early_eva_v2("Payload Evangelios V2 no es UTF-8 valido");
    };
    let fp = fnv1a_fingerprint(&spec_arr, payload_bytes, f1, f2, veh);
    let Some((part, total_parts)) = fetch_cached_or_render_part(fp, part_index as usize, out_cap, || {
        let req = parse_evangelios_v2_tsv_payload(payload_str, spec, f1, f2, veh)
            .ok_or_else(|| "TSV payload vacio".to_string())?;
        let rendered = render_manual_parts(&req)?;
        Ok(rendered
            .into_iter()
            .map(|r| CachedEvaPart {
                total_pages: r.total_pages,
                peak_working_bytes: r.peak_working_bytes,
                pdf_bytes: r.pdf_bytes,
            })
            .collect())
    }) else {
        if let Ok(mut g) = LAST_EVA_V2_PARTS_COUNT.lock() {
            *g = 0;
        }
        return 0;
    };
    if let Ok(mut g) = LAST_EVA_V2_PARTS_COUNT.lock() {
        *g = total_parts;
    }
    if part.pdf_bytes.len() > out_cap {
        set_last_eva_v2_error(format!(
            "Buffer out_cap={} insuficiente para PDF Evangelios V2 ({} B)",
            out_cap,
            part.pdf_bytes.len()
        ));
        return 0;
    }
    let dst = unsafe { core::slice::from_raw_parts_mut(out_ptr, part.pdf_bytes.len()) };
    dst.copy_from_slice(&part.pdf_bytes);
    if !desc_ptr.is_null() && (desc_ptr as usize) >= 4096 {
        unsafe {
            desc_ptr.write(PdfSessionExportDesc {
                magic: PDF_SESSION_DESC_MAGIC,
                total_pages: part.total_pages as u32,
                pdf_len: part.pdf_bytes.len() as u32,
                peak_ram_bytes: part.peak_working_bytes as u32,
            });
        }
    }
    part.pdf_bytes.len()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn test_parse_evangelios_v2_tsv_sanitizes_bidi_and_preserves_lrm_rlm_alm() {
        let spec = EditionRenderSpec::from_edition_id(17);
        let dirty_tsv = "META\tar\tMRK\tإنجيل\u{202E}X\t\t\t0\t\nGUARDA\tخطوة\tأعد\tأشرق\tسؤال\tتطبيق\t1\nENC\tM\tmrk-01\tMRK\t1\t1\t1\t1\tsym-boat-net\tMRK 1\tISA 40\tصوت\u{2067}BAD\u{061C}\nV\tM\t1\t1\t1\tبِسْمِ\u{202E}Z\u{200F}\u{0007}\u{200E}";
        let parsed = parse_evangelios_v2_tsv_payload(dirty_tsv, spec, &[], None, None)
            .expect("valid TSV");
        assert!(!parsed.book_title.contains('\u{202E}'));
        assert!(!parsed.encounters[0].echo_text.contains('\u{2067}'));
        assert!(parsed.encounters[0].echo_text.contains('\u{061C}'));
        let vtxt = &parsed.encounters[0].verses[0].text;
        assert!(!vtxt.contains('\u{202E}'));
        assert!(!vtxt.contains('\u{0007}'));
        assert!(vtxt.contains('\u{200F}'));
        assert!(vtxt.contains('\u{200E}'));
    }

    #[test]
    fn test_parse_evangelios_v2_tsv_explicit_script_fixes_arab_question_and_hebr_rtl() {
        let spec = EditionRenderSpec::from_edition_id(17);
        let arab_tsv = "META\tar\tMRK\tإنجيل مرقس\t1:1 – 1:3\t\t0\t\tArab\tarab\nGUARDA\t؟\tأعد\tأشرق\tسؤال\tتطبيق\t1\nENC\tM\tmrk-01\tMRK\t1\t1\t1\t1\tsym-boat-net\t1:1-3\tإشعياء 40:3\tصوت\nV\tM\t1\t1\t1\tبدء إنجيل";
        let ar = parse_evangelios_v2_tsv_payload(arab_tsv, spec, &[], None, None).expect("arab TSV");
        assert!(ar.guarda.is_rtl);
        assert_eq!(ar.guarda.step_label, "؟");

        let hebr_tsv = "META\tydd\tMRK\tמאַרקוס\t1:1 – 1:3\t\t0\t\tHebr\thebr\nGUARDA\t?\tRetell\tShine\tQ\tStep\t0\nENC\tM\tmrk-01\tMRK\t1\t1\t1\t1\tsym-boat-net\t1:1-3\tYeshayahu 40:3\tKol\nV\tM\t1\t1\t1\tאין אָנהייב";
        let ydd = parse_evangelios_v2_tsv_payload(hebr_tsv, spec, &[], None, None).expect("hebr TSV");
        assert!(!ydd.guarda.is_rtl, "Bridge guarda text in English must stay LTR (false) even for Hebr books");
        assert_eq!(ydd.guarda.step_label, "?");
    }

    #[test]
    fn test_evangelios_v2_wasm_cache_hits_on_multipart_and_invalidates_on_change() {
        clear_evangelios_v2_cache();
        let render_calls = AtomicUsize::new(0);
        let fp1 = fnv1a_fingerprint(&[1u8; 16], b"payload-a", &[1u8; 128], None, None);
        let mk_parts = |tag: u8| -> Result<Vec<CachedEvaPart>, String> {
            render_calls.fetch_add(1, Ordering::SeqCst);
            Ok(vec![
                CachedEvaPart { total_pages: 4, peak_working_bytes: 1024, pdf_bytes: vec![tag, 1] },
                CachedEvaPart { total_pages: 4, peak_working_bytes: 1024, pdf_bytes: vec![tag, 2] },
            ])
        };

        let (p0, tot0) = fetch_cached_or_render_part(fp1, 0, 1024, || mk_parts(10)).expect("part 0");
        assert_eq!(tot0, 2);
        assert_eq!(p0.pdf_bytes, vec![10, 1]);
        assert_eq!(render_calls.load(Ordering::SeqCst), 1);

        // Parte 1 con misma huella debe golpear caché O(1) sin re-renderizar, y liberar caché al terminar.
        let (p1, tot1) = fetch_cached_or_render_part(fp1, 1, 1024, || mk_parts(99)).expect("part 1");
        assert_eq!(tot1, 2);
        assert_eq!(p1.pdf_bytes, vec![10, 2]);
        assert_eq!(render_calls.load(Ordering::SeqCst), 1);
        assert!(LAST_EVA_V2_PARTS.lock().unwrap().is_none(), "cache must clear after final part");

        // Huella distinta debe re-renderizar limpiamente.
        let fp2 = fnv1a_fingerprint(&[2u8; 16], b"payload-b", &[1u8; 128], None, None);
        let (p2, _) = fetch_cached_or_render_part(fp2, 0, 1024, || mk_parts(20)).expect("part 0 fp2");
        assert_eq!(p2.pdf_bytes, vec![20, 1]);
        assert_eq!(render_calls.load(Ordering::SeqCst), 2);
        clear_evangelios_v2_cache();
    }

    #[test]
    fn test_evangelios_v2_wasm_preserves_cache_on_part0_overflow_and_propagates_real_error() {
        clear_evangelios_v2_cache();
        let render_calls = AtomicUsize::new(0);
        let fp_big = fnv1a_fingerprint(&[3u8; 16], b"big-payload", &[1u8; 128], None, None);
        let big_pdf = vec![7u8; 2048];
        let (p_small_cap, tot) = fetch_cached_or_render_part(fp_big, 0, 512, || {
            render_calls.fetch_add(1, Ordering::SeqCst);
            Ok(vec![CachedEvaPart {
                total_pages: 6,
                peak_working_bytes: 4096,
                pdf_bytes: big_pdf.clone(),
            }])
        })
        .expect("single big part");
        assert_eq!(tot, 1);
        assert_eq!(p_small_cap.pdf_bytes.len(), 2048);
        assert!(LAST_EVA_V2_PARTS.lock().unwrap().is_some(), "overflow retry must keep part 0 cached");

        let (p_retry, _) = fetch_cached_or_render_part(fp_big, 0, 4096, || {
            render_calls.fetch_add(1, Ordering::SeqCst);
            unreachable!("retry 6->12 MiB on part 0 must hit cache")
        })
        .expect("retry hit");
        assert_eq!(p_retry.pdf_bytes.len(), 2048);
        assert_eq!(render_calls.load(Ordering::SeqCst), 1);
        assert!(LAST_EVA_V2_PARTS.lock().unwrap().is_none(), "cache clears once retry fits in out_cap");

        let fp_err = fnv1a_fingerprint(&[4u8; 16], b"err-payload", &[1u8; 128], None, None);
        *LAST_EVA_V2_PARTS_COUNT.lock().unwrap() = 5;
        let err_res = fetch_cached_or_render_part(fp_err, 0, 4096, || {
            Err("Oráculo Evangelios V2 rechazó test".to_string())
        });
        assert!(err_res.is_none());
        assert_eq!(*LAST_EVA_V2_PARTS_COUNT.lock().unwrap(), 0, "error must reset parts count to 0");
        assert!(get_last_eva_v2_error_string().contains("Oráculo Evangelios V2"));

        let spec = EditionRenderSpec::from_edition_id(17);
        let luk_tsv = "META\tes\tLUK\tLucas\t1:1-38\t\t0\t\tLatn\tlatn\nGUARDA\t?\tContar\tBrilla\tPregunta\tPaso\t0\nENC\tM\tluk-01\tLUK\t1\t1\t25\t0\tsym-lamp-road\t1:1-38\t\t\t1\nV\tM\t1\t1\t1\tPuesto que muchos.";
        let parsed = parse_evangelios_v2_tsv_payload(luk_tsv, spec, &[], None, None).expect("luk TSV");
        assert_eq!(parsed.encounters[0].pair_sub, Some(1), "TSV col 12 must pin luk-01 pair_sub=1");
        clear_evangelios_v2_cache();
    }

    #[test]
    fn test_evangelios_v2_wasm_f2_fingerprint_miss_and_out_cap_overflow_error() {
        clear_evangelios_v2_cache();
        let f1 = [0x11u8; 128];
        let mut f2_a = [0x22u8; 128];
        let mut f2_b = [0x33u8; 128];
        f2_a[64] = 0xAA;
        f2_b[64] = 0xBB;
        let fp_no_f2 = fnv1a_fingerprint(&[5u8; 16], b"same", &f1, None, None);
        let fp_f2_a = fnv1a_fingerprint(&[5u8; 16], b"same", &f1, Some(&f2_a), None);
        let fp_f2_b = fnv1a_fingerprint(&[5u8; 16], b"same", &f1, Some(&f2_b), None);
        assert_ne!(fp_no_f2, fp_f2_a, "f2 None vs Some must invalidate fingerprint");
        assert_ne!(fp_f2_a, fp_f2_b, "f2 content change of same length must invalidate fingerprint");

        let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let real_f1 = std::fs::read(manifest_dir.join("../../web/assets/fonts/CharisSIL-Regular.ttf"))
            .expect("CharisSIL-Regular.ttf");
        let spec = EditionRenderSpec::from_edition_id(17);
        let lp = spec.leading_pct.to_le_bytes();
        let fp = spec.font_tenths_pt.to_le_bytes();
        let spec_bytes: [u8; 16] = [
            spec.edition_id,
            spec.flags,
            lp[0],
            lp[1],
            spec.inner_margin_mm,
            spec.outer_margin_mm,
            spec.top_margin_mm,
            spec.tracking_thousandths_em,
            fp[0],
            fp[1],
            spec.columns,
            spec.paper_code,
            spec.rule_width_hundredths_pt,
            spec.collation_step,
            spec.reserved[0],
            spec.reserved[1],
        ];
        let payload = b"META\tes\tMRK\tMarcos\t1:1-2\t\t0\t\tLatn\tlatn\nGUARDA\t?\tContar\tBrilla\tPregunta\tPaso\t0\nENC\tM\tmrk-01\tMRK\t1\t1\t1\t1\tsym-lamp-road\t1:1-2\t\t\t1\nV\tM\t1\t1\t1\tPrincipio del evangelio de Jesucristo.";
        let mut tiny_out = vec![0u8; 64];
        let written = unsafe {
            wasm_render_evangelios_v2_manual(
                real_f1.as_ptr(),
                real_f1.len(),
                std::ptr::null(),
                0,
                std::ptr::null(),
                0,
                spec_bytes.as_ptr(),
                spec_bytes.len(),
                payload.as_ptr(),
                payload.len(),
                0,
                std::ptr::null_mut(),
                tiny_out.as_mut_ptr(),
                tiny_out.len(),
            )
        };
        assert_eq!(written, 0, "tiny out_cap must return 0");
        let mut err_buf = vec![0u8; 256];
        let err_len = unsafe { wasm_evangelios_v2_last_error(err_buf.as_mut_ptr(), err_buf.len()) };
        let err_msg = String::from_utf8_lossy(&err_buf[..err_len]);
        assert!(err_msg.contains("out_cap="), "Expected out_cap overflow error, got `{err_msg}`");

        // SLICE-EV2NB-05: falla temprana C-ABI (UTF-8 inválido o puntero nulo) tras éxito previo debe
        // resetear LAST_EVA_V2_PARTS_COUNT a 0 y poblar wasm_evangelios_v2_last_error.
        *LAST_EVA_V2_PARTS_COUNT.lock().unwrap() = 3;
        let bad_utf8 = [0xFFu8, 0xFEu8, 0xFDu8];
        let mut dummy_out = vec![0u8; 8192];
        let mut fake_page = [0u8; 8192];
        let out_ptr = fake_page.as_mut_ptr();
        let w_bad = if (out_ptr as usize) >= 4096 {
            unsafe {
                wasm_render_evangelios_v2_manual(
                    real_f1.as_ptr(),
                    real_f1.len(),
                    std::ptr::null(),
                    0,
                    std::ptr::null(),
                    0,
                    spec_bytes.as_ptr(),
                    spec_bytes.len(),
                    bad_utf8.as_ptr(),
                    bad_utf8.len(),
                    0,
                    std::ptr::null_mut(),
                    out_ptr,
                    fake_page.len(),
                )
            }
        } else {
            unsafe {
                wasm_render_evangelios_v2_manual(
                    std::ptr::null(),
                    0,
                    std::ptr::null(),
                    0,
                    std::ptr::null(),
                    0,
                    spec_bytes.as_ptr(),
                    spec_bytes.len(),
                    bad_utf8.as_ptr(),
                    bad_utf8.len(),
                    0,
                    std::ptr::null_mut(),
                    dummy_out.as_mut_ptr(),
                    dummy_out.len(),
                )
            }
        };
        assert_eq!(w_bad, 0);
        assert_eq!(wasm_evangelios_v2_last_parts_count(), 0);
        let err2_len = unsafe { wasm_evangelios_v2_last_error(err_buf.as_mut_ptr(), err_buf.len()) };
        assert!(err2_len > 0, "Early C-ABI failure must record explicit error");
        clear_evangelios_v2_cache();
    }
}
