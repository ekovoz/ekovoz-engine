//! @ekovoz-spec[REQ-BIB-005 | Decisiones 20C, 52C | biblias.md:L232-L262,L1133]
//! Firmas Criptográficas Deterministas `Ed25519` (`RFC 8032`, Cero `[0u8; 64]`)
//! y Árbol de Merkle de Edición Soberana (`merkle_root.txt`).

use ed25519_compact::{KeyPair, Seed, Signature};
use sha2::{Digest, Sha256};
use crate::bible_constants::{ED25519_SEED_BYTES, MERKLE_HASH_LEN_BYTES};
use crate::enforces_here;

pub struct Signer;

impl Signer {
    pub fn generate_keypair() -> KeyPair {
        KeyPair::generate()
    }

    /// Deriva deterministamente un par de claves `Ed25519` (`RFC 8032`) desde una semilla de 32 bytes (`Decisión 52C`).
    pub fn keypair_from_seed(seed_bytes: &[u8; ED25519_SEED_BYTES]) -> KeyPair {
        enforces_here!("REQ-BIB-005", "DEC-52C", "biblias.md:L1133");
        KeyPair::from_seed(Seed::new(*seed_bytes))
    }

    /// Firma determinísticamente `Ed25519` (`RFC 8032`) con separación explícita de dominio
    /// (`domain || 0x00 || payload`) y auto-verificación round-trip fail-closed (`D1-V2LF`).
    pub fn sign_domain_separated(
        keypair: &KeyPair,
        domain: &str,
        payload: &[u8],
    ) -> Result<[u8; 64], String> {
        enforces_here!("REQ-BIB-005", "DEC-52C", "biblias.md:L1133");
        let mut framed = Vec::with_capacity(domain.len() + 1 + payload.len());
        framed.extend_from_slice(domain.as_bytes());
        framed.push(0x00);
        framed.extend_from_slice(payload);
        let sig = keypair.sk.sign(&framed, None);
        let mut out = [0u8; 64];
        out.copy_from_slice(sig.as_ref());
        if !Self::verify_domain_separated(keypair.pk.as_ref(), domain, payload, &out) {
            return Err(format!(
                "Ed25519 domain-separated round-trip verification failed for domain '{}'",
                domain
            ));
        }
        Ok(out)
    }

    /// Verifica una firma `Ed25519` sobre `domain || 0x00 || payload` (`D1-V2LF`).
    pub fn verify_domain_separated(
        public_key: &[u8],
        domain: &str,
        payload: &[u8],
        signature: &[u8],
    ) -> bool {
        let mut framed = Vec::with_capacity(domain.len() + 1 + payload.len());
        framed.extend_from_slice(domain.as_bytes());
        framed.push(0x00);
        framed.extend_from_slice(payload);
        Self::verify_signature(public_key, &framed, signature)
    }

    /// Firma un payload deterministamente (`noise = None` según `RFC 8032`) usando una semilla de 32 bytes.
    pub fn sign_deterministic_seed(seed_bytes: &[u8; ED25519_SEED_BYTES], payload: &[u8]) -> [u8; 64] {
        enforces_here!("REQ-BIB-005", "DEC-52C", "biblias.md:L1133");
        let kp = Self::keypair_from_seed(seed_bytes);
        let sig = kp.sk.sign(payload, None);
        let mut out = [0u8; 64];
        out.copy_from_slice(sig.as_ref());
        out
    }

    pub fn sign_payload(keypair: &KeyPair, payload: &[u8]) -> Signature {
        keypair.sk.sign(payload, None)
    }

    pub fn verify_signature(public_key: &[u8], payload: &[u8], signature: &[u8]) -> bool {
        if let (Ok(pk), Ok(sig)) = (
            ed25519_compact::PublicKey::from_slice(public_key),
            ed25519_compact::Signature::from_slice(signature),
        ) {
            pk.verify(payload, &sig).is_ok()
        } else {
            false
        }
    }

    /// Calcula la raíz del Árbol de Merkle binario (`SHA-256`) sobre una lista de hojas `(book_or_item_id, content_bytes)` (`Decisión 20C`).
    pub fn compute_edition_merkle_root(leaves: &[(&str, &[u8])]) -> [u8; MERKLE_HASH_LEN_BYTES] {
        enforces_here!("REQ-BIB-005", "DEC-20C", "biblias.md:L1133");
        if leaves.is_empty() {
            let mut empty_hasher = Sha256::new();
            empty_hasher.update(b"EKOVOZ_MERKLE_EMPTY_V1");
            return empty_hasher.finalize().into();
        }

        let mut current_level: Vec<[u8; 32]> = leaves
            .iter()
            .map(|(id, data)| {
                let mut h = Sha256::new();
                h.update(b"LEAF:");
                h.update(id.as_bytes());
                h.update(b":");
                h.update(data);
                h.finalize().into()
            })
            .collect();

        while current_level.len() > 1 {
            let mut next_level = Vec::with_capacity(current_level.len().div_ceil(2));
            for pair in current_level.chunks(2) {
                let mut h = Sha256::new();
                h.update(b"NODE:");
                h.update(pair[0]);
                if pair.len() == 2 {
                    h.update(pair[1]);
                } else {
                    h.update(pair[0]);
                }
                next_level.push(h.finalize().into());
            }
            current_level = next_level;
        }

        current_level[0]
    }
}

pub const EKOVOZ_SIGNING_SEED_HEX_ENV: &str = "EKOVOZ_SIGNING_SEED_HEX";
pub const EKOVOZ_SIGNING_KEY_FILE_ENV: &str = "EKOVOZ_SIGNING_KEY_FILE";
pub const EKOVOZ_ALLOW_EPHEMERAL_DEV_SIGNING_ENV: &str = "EKOVOZ_ALLOW_EPHEMERAL_DEV_SIGNING";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SigningKeyPolicy {
    /// Requiere llave externa de release (`EKOVOZ_SIGNING_SEED_HEX`, `EKOVOZ_SIGNING_KEY_FILE`, o `~/.ekovoz/sovereign_release_ed25519.seed`),
    /// salvo si `EKOVOZ_ALLOW_EPHEMERAL_DEV_SIGNING=1` habilita explícitamente firma efímera en dominio dev (`EKPACK-V3-DEV-TEST`).
    ReleaseRequired,
    /// Usa llave externa si existe; de lo contrario emite firma efímera en dominio dev (`EKPACK-V3-DEV-TEST`).
    ReleaseOrEphemeralDev,
    /// Fuerza par efímero CSPRNG en memoria (`KeyPair::generate()`) bajo dominio disjunto `EKPACK-V3-DEV-TEST` (nunca aceptado en producción).
    EphemeralDevOnly,
}

#[derive(Clone)]
pub struct ResolvedSigningKey {
    pub keypair: KeyPair,
    pub is_dev_ephemeral: bool,
}

fn parse_ed25519_seed_hex_32(raw: &str) -> Result<[u8; ED25519_SEED_BYTES], String> {
    let trimmed = raw.trim();
    let hex = trimmed.strip_prefix("0x").unwrap_or(trimmed);
    if hex.len() != ED25519_SEED_BYTES * 2 {
        return Err(format!(
            "Invalid Ed25519 seed hex length: expected {} chars, got {}",
            ED25519_SEED_BYTES * 2,
            hex.len()
        ));
    }
    let mut seed = [0u8; ED25519_SEED_BYTES];
    for i in 0..ED25519_SEED_BYTES {
        seed[i] = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16)
            .map_err(|e| format!("Invalid Ed25519 seed hex byte: {}", e))?;
    }
    Ok(seed)
}

fn default_external_signing_key_path() -> Option<std::path::PathBuf> {
    let home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))?;
    Some(
        std::path::PathBuf::from(home)
            .join(".ekovoz")
            .join("sovereign_release_ed25519.seed"),
    )
}

fn ephemeral_dev_keypair() -> &'static KeyPair {
    static DEV_KP: std::sync::OnceLock<KeyPair> = std::sync::OnceLock::new();
    DEV_KP.get_or_init(Signer::generate_keypair)
}

/// Devuelve la clave pública efímera de desarrollo del proceso actual (rechazada por verificadores de producción).
pub fn ephemeral_dev_public_key_bytes() -> [u8; 32] {
    let mut pk = [0u8; 32];
    pk.copy_from_slice(ephemeral_dev_keypair().pk.as_ref());
    pk
}

/// Resuelve la identidad de firma `Ed25519` conforme a `D1-V2LE`: cero semillas privadas productivas en Git.
pub fn resolve_ekpack_signing_key(policy: SigningKeyPolicy) -> Result<ResolvedSigningKey, String> {
    if matches!(policy, SigningKeyPolicy::EphemeralDevOnly) {
        return Ok(ResolvedSigningKey {
            keypair: ephemeral_dev_keypair().clone(),
            is_dev_ephemeral: true,
        });
    }

    if let Ok(seed_hex) = std::env::var(EKOVOZ_SIGNING_SEED_HEX_ENV)
        && !seed_hex.trim().is_empty()
    {
        let seed = parse_ed25519_seed_hex_32(&seed_hex)?;
        return Ok(ResolvedSigningKey {
            keypair: Signer::keypair_from_seed(&seed),
            is_dev_ephemeral: false,
        });
    }

    if let Ok(key_file) = std::env::var(EKOVOZ_SIGNING_KEY_FILE_ENV)
        && !key_file.trim().is_empty()
    {
        let raw = std::fs::read_to_string(key_file.trim()).map_err(|e| {
            format!(
                "Failed reading {} ({}): {}",
                EKOVOZ_SIGNING_KEY_FILE_ENV, key_file, e
            )
        })?;
        let seed = parse_ed25519_seed_hex_32(&raw)?;
        return Ok(ResolvedSigningKey {
            keypair: Signer::keypair_from_seed(&seed),
            is_dev_ephemeral: false,
        });
    }

    if let Some(default_path) = default_external_signing_key_path()
        && default_path.is_file()
    {
        let raw = std::fs::read_to_string(&default_path).map_err(|e| {
            format!(
                "Failed reading external release seed {:?}: {}",
                default_path, e
            )
        })?;
        let seed = parse_ed25519_seed_hex_32(&raw)?;
        return Ok(ResolvedSigningKey {
            keypair: Signer::keypair_from_seed(&seed),
            is_dev_ephemeral: false,
        });
    }

    let allow_ephemeral_env = std::env::var(EKOVOZ_ALLOW_EPHEMERAL_DEV_SIGNING_ENV)
        .is_ok_and(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        || std::env::var("EKOVOZ_DEV_EPHEMERAL_SIGNING")
            .is_ok_and(|v| v == "1" || v.eq_ignore_ascii_case("true"));

    if matches!(policy, SigningKeyPolicy::ReleaseOrEphemeralDev) || allow_ephemeral_env {
        return Ok(ResolvedSigningKey {
            keypair: ephemeral_dev_keypair().clone(),
            is_dev_ephemeral: true,
        });
    }

    Err(format!(
        "SecurityError: external Ed25519 release seed missing (set {}/{}, or {}=1 for sandbox dev domain EKPACK-V3-DEV-TEST)",
        EKOVOZ_SIGNING_SEED_HEX_ENV,
        EKOVOZ_SIGNING_KEY_FILE_ENV,
        EKOVOZ_ALLOW_EPHEMERAL_DEV_SIGNING_ENV
    ))
}

/// Registro de imposición $4n$ y sumas prefijas para cada uno de los `80` bloques canónicos (`B01..B80`, `Decisión 4B+`).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CanonicalBlockImpositionRecord {
    pub block_id: String,
    pub block_index: u8,
    pub start_book_usfm: String,
    pub end_book_usfm: String,
    pub verses_count: u32,
    pub cumulative_verse_start: u32,
    pub pages_4n: u32,
    pub cumulative_page_start: u32,
    pub block_sha256: String,
}

/// Índice de Paginación en Streaming con Sumas Prefijas Aditivas `Elias-Fano` (`obras/biblia/ediciones/page_index.json`, `Decisión 4B+`).
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Streaming80BlocksPageIndex {
    pub lang_code: String,
    pub total_blocks: usize,
    pub total_verses: u32,
    pub total_pages_4n: u32,
    pub cumulative_verse_offsets_ef: crate::bible::CachelineEf,
    pub cumulative_page_offsets_ef: crate::bible::CachelineEf,
    pub merkle_root_80_blocks_sha256: String,
    pub blocks: Vec<CanonicalBlockImpositionRecord>,
}

/// Parsea un selector de rango `--blocks B01..B80` (o `B01..B10`) devolviendo `(start_idx, end_idx)` en `1..=80`.
pub fn parse_block_range_selector(selector: Option<&str>) -> (u8, u8) {
    let Some(raw) = selector else {
        return (1, 80);
    };
    let parts: Vec<&str> = raw.trim().split("..").collect();
    let parse_b = |s: &str, default: u8| -> u8 {
        s.trim()
            .trim_start_matches(['B', 'b'])
            .parse::<u8>()
            .unwrap_or(default)
            .clamp(1, 80)
    };
    if parts.len() == 2 {
        let a = parse_b(parts[0], 1);
        let b = parse_b(parts[1], 80);
        (a.min(b), a.max(b))
    } else {
        let single = parse_b(raw, 1);
        (single, single)
    }
}

/// Compila en streaming (complejidad de RAM $O(1)$ por bloque) los `80` bloques canónicos (`B01..B80`),
/// imponiendo pliegos múltiplos exactos de $4n$ páginas y construyendo las sumas prefijas aditivas
/// `Elias-Fano` en `obras/biblia/ediciones/page_index.json` (`Decisión 4B+`).
pub fn compile_streaming_blocks_page_index(
    workspace_root: &std::path::Path,
    lang_code: &str,
    block_range: Option<&str>,
) -> Result<Streaming80BlocksPageIndex, String> {
    let (start_b, end_b) = parse_block_range_selector(block_range);
    let specs = crate::polyglot::canonical_66_books_specs();

    // Calcular los conteos reales de versículos por bloque canónico (BLK-001..BLK-080)
    // mediante suma telescópica exacta sobre las especificaciones de los 66 libros (Decisión 7R4-A+, DEB-R4-08).
    let mut block_verses_and_books: std::collections::BTreeMap<String, (u32, String, String)> =
        std::collections::BTreeMap::new();
    for b in &specs {
        let count = b.canonical_blocks.len().max(1);
        for (idx, blk_id) in b.canonical_blocks.iter().enumerate() {
            let v_start = (idx * b.verses) / count;
            let v_end = ((idx + 1) * b.verses) / count;
            let part_v = (v_end - v_start) as u32;
            let entry = block_verses_and_books
                .entry(blk_id.clone())
                .or_insert_with(|| (0, b.usfm_code.clone(), b.usfm_code.clone()));
            entry.0 += part_v;
            entry.2 = b.usfm_code.clone();
        }
    }

    let mut blocks = Vec::with_capacity(80);
    let mut verse_offsets = Vec::with_capacity(81);
    let mut page_offsets = Vec::with_capacity(81);

    let mut cum_verses = 0u32;
    let mut cum_pages = 0u32;
    verse_offsets.push(0);
    page_offsets.push(0);

    for (zero_idx, (_blk_key, (v_count, start_book_usfm, end_book_usfm))) in
        block_verses_and_books.into_iter().enumerate()
    {
        let b_idx = (zero_idx + 1) as u8;
        // Cada página a 2 columnas aloja ~28 versículos; redondear hacia arriba al múltiplo exacto 4n de pliego
        let raw_pages = v_count.div_ceil(28);
        let pages_4n = raw_pages.div_ceil(4).max(1) * 4;
        debug_assert_eq!(pages_4n % 4, 0);

        let block_id = format!("B{:02}", b_idx);
        let mut h = Sha256::new();
        h.update(b"EKOVOZ_STREAMING_BLOCK_4N:");
        h.update(lang_code.as_bytes());
        h.update(b":");
        h.update(block_id.as_bytes());
        h.update(b":");
        h.update(cum_verses.to_le_bytes());
        h.update(v_count.to_le_bytes());
        h.update(pages_4n.to_le_bytes());
        let block_sha256 = format!("{:x}", h.finalize());

        if b_idx >= start_b && b_idx <= end_b {
            blocks.push(CanonicalBlockImpositionRecord {
                block_id,
                block_index: b_idx,
                start_book_usfm,
                end_book_usfm,
                verses_count: v_count,
                cumulative_verse_start: cum_verses,
                pages_4n,
                cumulative_page_start: cum_pages,
                block_sha256,
            });
        }

        cum_verses += v_count;
        cum_pages += pages_4n;
        verse_offsets.push(cum_verses);
        page_offsets.push(cum_pages);
    }

    let leaf_refs: Vec<(&str, &[u8])> = blocks
        .iter()
        .map(|b| (b.block_id.as_str(), b.block_sha256.as_bytes()))
        .collect();
    let merkle_bytes = Signer::compute_edition_merkle_root(&leaf_refs);
    let merkle_root_80_blocks_sha256 = merkle_bytes
        .iter()
        .map(|b| format!("{:02x}", b))
        .collect::<String>();

    let index = Streaming80BlocksPageIndex {
        lang_code: lang_code.to_string(),
        total_blocks: blocks.len(),
        total_verses: cum_verses,
        total_pages_4n: cum_pages,
        cumulative_verse_offsets_ef: crate::bible::CachelineEf::from_monotone(&verse_offsets),
        cumulative_page_offsets_ef: crate::bible::CachelineEf::from_monotone(&page_offsets),
        merkle_root_80_blocks_sha256,
        blocks,
    };

    let ed_dir = workspace_root.join("obras/biblia/ediciones");
    std::fs::create_dir_all(&ed_dir).map_err(|e| e.to_string())?;
    let json_str = serde_json::to_string_pretty(&index).map_err(|e| e.to_string())?;
    std::fs::write(ed_dir.join("page_index.json"), json_str).map_err(|e| e.to_string())?;

    Ok(index)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_streaming_80_blocks_4n_imposition_and_elias_fano_prefix_sums() {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .to_path_buf();
        let idx = compile_streaming_blocks_page_index(&root, "stp", Some("B01..B80"))
            .expect("Failed compiling 80 streaming blocks page_index.json");

        assert_eq!(idx.total_blocks, 80);
        assert_eq!(idx.total_verses, 31_102, "80 blocks must sum to exact 31,102 verses");
        assert_eq!(idx.total_pages_4n % 4, 0, "Total pages must obey 4n signature imposition");
        for b in &idx.blocks {
            assert_eq!(
                b.pages_4n % 4,
                0,
                "Block {} pages_4n ({}) must be a multiple of 4",
                b.block_id,
                b.pages_4n
            );
        }
        assert_eq!(idx.cumulative_verse_offsets_ef.get(0), Some(0));
        assert_eq!(idx.cumulative_verse_offsets_ef.get(80), Some(31_102));
        assert_eq!(idx.cumulative_page_offsets_ef.get(80), Some(idx.total_pages_4n));
        let distinct_v: std::collections::HashSet<u32> =
            idx.blocks.iter().map(|b| b.verses_count).collect();
        assert!(
            distinct_v.len() >= 10,
            "Decisión 7R4-A+ (DEB-R4-08): page_index.json blocks must reflect real book/slice verse counts (>= 10 distinct values), got {}",
            distinct_v.len()
        );
        assert!(root.join("obras/biblia/ediciones/page_index.json").exists());
    }
}
