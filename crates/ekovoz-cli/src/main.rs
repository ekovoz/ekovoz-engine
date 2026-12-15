mod cascade_cli;
mod evangelios_v2_cli;
mod evangelios_v2_cutoff;
mod felices_pack_cli;
mod inbox_triage;
mod plate_markup;
mod quine_builder;

use cascade_cli::{
    compile_sovereign_bible_flow_work, execute_apply_cascade_cli_with_maintainer_override,
};
use clap::{Parser, Subcommand};
use plate_markup::{
    Corpus, MaskData, NATIVE_HEIGHT, NATIVE_WIDTH, UNIVERSAL_FONT_CHAIN, build_plate_box_markup,
    generate_binding_diagram,
};
use quine_builder::{get_leeme_text, get_share_text};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Parser)]
#[command(
    name = "ekovoz-cli",
    version = "1.0",
    about = "CLI Canónico de la Plataforma Ekovoz"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Compila una obra a partir de su manifiesto
    Compile {
        #[arg(short, long)]
        work: String,
        #[arg(short, long)]
        lang: String,
        #[arg(long)]
        force_unvetted_stress_test: bool,
        #[arg(short, long, default_value = "all")]
        profile: String,
        #[arg(short = 'P', long, default_value = "a4")]
        paper: String,
    },
    VerifyCanon {
        #[arg(short, long)]
        work: String,
    },
    Pack {
        #[arg(short, long)]
        work: String,
        #[arg(short, long)]
        input: String,
        #[arg(short, long, default_value = "fast")]
        speed: String,
    },
    /// Crea el andamiaje declarativo para un nuevo idioma en languages/<código>/lang.toml
    NewLang {
        #[arg(short, long)]
        code: String,
        #[arg(short, long)]
        name: String,
        #[arg(short, long)]
        autonym: String,
        #[arg(short, long, default_value = "Latin")]
        script: String,
        #[arg(short, long, default_value = "ltr")]
        direction: String,
        #[arg(short, long, default_value = "Noto Sans")]
        font: String,
    },
    /// Inicializa una nueva obra canónica en obras/<work_id>/
    NewWork {
        #[arg(short, long)]
        work_id: String,
        #[arg(short, long)]
        title: String,
        #[arg(short, long, default_value = "C")]
        class: String,
    },
    /// Actualiza la Relación Maestra Planetaria (MASTER_CENSUS.json + RELACION_MAESTRA.md)
    Census {
        #[arg(long)]
        update: bool,
    },
    /// Extrae en < 2s la Piedra Rosetta Multi-Pivote (0 Tokens) para una lengua
    ExtractRosetta {
        #[arg(short, long)]
        lang: String,
    },
    /// Ejecuta la síntesis de las 5 Oleadas del AT o la Cascada Filogenética de 2 Saltos
    CompleteBible {
        #[arg(short, long)]
        lang: String,
        #[arg(short, long, default_value_t = 0)]
        wave: u8,
    },
    /// Moderniza un registro clásico mediante Triaje Diacrónico en 3 Niveles (AoA<=11, MDD<=2.6)
    ModernizeRegister {
        #[arg(short, long)]
        lang: String,
    },
    /// Audita un USFM externo con Versification Sniffing (GOLD-500) y 8 Candados
    AuditExternal {
        #[arg(short, long)]
        lang: String,
        #[arg(short, long)]
        input: String,
    },
    /// Aplica un parche comunitario en texto puro (0 Bytes Audio) al ledger CRDT <lang>.wal.jsonl y propaga L1-L5
    ApplyPatch {
        #[arg(short, long)]
        lang: String,
        #[arg(long, default_value = "L2")]
        level: String,
        #[arg(long, default_value = "")]
        target: String,
        #[arg(long, default_value = "")]
        replacement: String,
        #[arg(short, long)]
        file: Option<String>,
    },
    /// Cruza códigos Strong (H/G) con Concepticon 3.x, CLDF/Lexibank, ASJP v20 y CLICS-3
    CldfMirror {
        #[arg(short, long)]
        lang: String,
        #[arg(short, long)]
        strongs: String,
    },
    /// Exporta por Materialización Tardía (< 25 ms) los 6 artefactos abiertos CC0-1.0 para traductores
    ExportTaller {
        #[arg(short, long)]
        lang: String,
        #[arg(short, long, default_value = "dist/taller")]
        out_dir: String,
    },
    /// Verifica y sincroniza las tablas e índices canónicos en obras/biblia/polyglot_matrix/
    FetchSources,
    /// Construye la Matriz Original de 14 Columnas para los 66 libros canónicos
    BuildMatrix,
    /// Empaqueta nombres neutros Clase C y bitfield de 12 Bytes de los 80 bloques
    StealthPack {
        #[arg(short, long, default_value_t = 1)]
        block: u8,
    },
    /// Verifica criptográfica y estructuralmente un contenedor buscable .ekpack
    VerifyPack {
        #[arg(short, long, default_value = "es")]
        lang: String,
        #[arg(long, default_value = "")]
        commitment_preimage: String,
    },
    /// Ejecuta triaje de legibilidad intergeneracional en 3 niveles y deltas bimodales
    ModernizeAudit {
        #[arg(short, long, default_value = "es")]
        lang: String,
    },
    /// Construye una sesión de elicitación socrática de 15 micro-escenas
    ElicitSession {
        #[arg(short, long, default_value = "stp")]
        lang: String,
    },
    /// Propaga en cascada constitucional L1–L5 con overlay .ekpack y consentimiento soberano CARE (D9-V2G)
    ApplyCascade {
        #[arg(short, long, default_value = "stp")]
        lang: String,
        #[arg(long, default_value = "L2")]
        level: String,
        #[arg(long, default_value = "MAT.5.3")]
        target: String,
        #[arg(long, default_value = "")]
        replacement: String,
        #[arg(long)]
        patch_json: Option<String>,
        #[arg(long)]
        maintainer_override: Option<String>,
    },
    /// Sincroniza constantes canónicas de Biblia hacia JavaScript ESM
    SyncJsConstants {
        #[arg(short, long)]
        out: Option<String>,
    },
    /// Consolida lotes anónimos comunitarios (ekovoz-batch-v1), valida quórum Dawid-Skene + 8 candados y propaga L1–L5
    TriageInbox {
        #[arg(short, long)]
        lang: Option<String>,
        #[arg(short, long)]
        input: String,
        #[arg(long, default_value_t = 2)]
        min_reviewers: usize,
        #[arg(short, long)]
        out: Option<String>,
        #[arg(long, default_value_t = false)]
        apply: bool,
    },
    /// Compila una edición editorial autónoma (A4/Letter) desde packs/<lang>.ekpack y opcionalmente rasteriza canarios PNG via hayro 0.7.1
    ExportArchivePdf {
        #[arg(short, long)]
        lang: String,
        #[arg(short, long)]
        out: String,
        #[arg(long, default_value = "a4")]
        paper: String,
        #[arg(long, default_value_t = false)]
        large_print: bool,
        #[arg(long)]
        render_canary_pngs: Option<String>,
        #[arg(long)]
        json_receipt: Option<String>,
    },
    /// Compila Manuales Continuos de Evangelios V2 (`Libro 1..N`) sobre el motor único (`SLICE-EVA-V2-07`)
    ExportEvangeliosV2 {
        #[arg(short, long)]
        lang: Option<String>,
        #[arg(long)]
        langs: Option<String>,
        #[arg(short, long, default_value = "ALL")]
        book: String,
        #[arg(short, long, default_value = ".cache/ekovoz/evangelios_v2")]
        out_dir: String,
        #[arg(long, default_value = "a4")]
        paper: String,
        #[arg(long, default_value_t = false)]
        large_print: bool,
        #[arg(long)]
        diglossic_lang: Option<String>,
        #[arg(long)]
        only_encounters: Option<String>,
        #[arg(long)]
        ledger: Option<String>,
        #[arg(long)]
        render_canary_pngs: Option<String>,
        #[arg(long)]
        json_receipt: Option<String>,
    },
    /// Compila Los Felices (27 láminas, Mateo 5:1-12) directamente desde `.ekpack` (`SLICE-FEL229B-01`)
    CompileFelicesPack {
        #[arg(short, long)]
        lang: String,
        #[arg(short, long, default_value = "build/felices")]
        out_dir: String,
        #[arg(long, default_value = "a4")]
        paper: String,
    },
}

editorial_core::enforces_here!("REQ-BIB-017", "10C", "24C", "35C");

fn main() {
    if !Path::new("obras").exists() {
        let root = editorial_core::language::resolve_workspace_root();
        let _ = std::env::set_current_dir(&root);
    }
    let cli = Cli::parse();
    match &cli.command {
        Commands::Compile {
            work,
            lang,
            force_unvetted_stress_test,
            profile,
            paper,
        } => {
            let work_list: Vec<String> = if work == "all" {
                let mut list = Vec::new();
                if let Ok(entries) = fs::read_dir("obras") {
                    for entry in entries.flatten() {
                        if entry.path().is_dir()
                            && let Some(name) = entry.file_name().to_str()
                        {
                            list.push(name.to_string());
                        }
                    }
                }
                if list.is_empty() {
                    list.push("felices".to_string());
                }
                list.sort();
                list
            } else {
                vec![work.clone()]
            };

            for current_work in &work_list {
                println!(
                    "=== Compilando obra '{}' [{}] (papel: {}, profile: {}) ===",
                    current_work, lang, paper, profile
                );
                let workspace_root = editorial_core::language::resolve_workspace_root();
                let manifest_path_primary =
                    workspace_root.join(format!("obras/{}/manifest.toml", current_work));
                let manifest_path_fallback =
                    workspace_root.join(format!("contexto_{}/manifest.toml", current_work));
                let manifest_content = fs::read_to_string(&manifest_path_primary)
                    .or_else(|_| fs::read_to_string(&manifest_path_fallback))
                    .unwrap_or_else(|_| {
                        panic!("No se encontró manifest.toml para '{}'", current_work)
                    });
                let manifest: editorial_core::manifest::WorkManifest =
                    toml::from_str(&manifest_content).expect("Error al parsear manifest.toml");

                if manifest.is_flow_work() {
                    compile_sovereign_bible_flow_work(
                        &workspace_root,
                        current_work,
                        &manifest,
                        lang,
                        paper,
                        profile,
                        *force_unvetted_stress_test,
                    )
                    .unwrap_or_else(|e| {
                        panic!(
                            "Error compilando obra de flujo continuo '{}': {}",
                            current_work, e
                        )
                    });
                    continue;
                }

                if current_work == "evangelios" || manifest.granularity.as_deref() == Some("encounter") {
                    let v2_langs: Vec<String> = if lang == "all" {
                        evangelios_v2_cli::load_active_gospel_langs_from_shelf(&workspace_root)
                            .unwrap_or_else(|e| {
                                panic!("Error leyendo lenguas activas de Evangelios V2: {e}")
                            })
                    } else {
                        vec![lang.clone()]
                    };
                    let profile_lc = profile.to_ascii_lowercase();
                    let paper_arg = if profile_lc.contains("booklet") || profile_lc.contains("4n") {
                        if paper.eq_ignore_ascii_case("letter") {
                            "4n-letter"
                        } else {
                            "4n-a4"
                        }
                    } else {
                        paper.as_str()
                    };
                    for target_lang in v2_langs {
                        let out_dir = workspace_root
                            .join("dist")
                            .join(&target_lang)
                            .join("evangelios_v2");
                        evangelios_v2_cli::run_export_evangelios_v2(
                            &evangelios_v2_cli::ExportEvangeliosArgs {
                                lang: &target_lang,
                                book: "ALL",
                                out_dir: &out_dir,
                                paper: paper_arg,
                                large_print: profile_lc.contains("large") || profile_lc.contains("13"),
                                diglossic_lang: None,
                                only_encounters: None,
                                ledger_path: None,
                                render_canary_pngs: None,
                                json_receipt: None,
                            },
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "Error compilando Evangelios V2 '{}': {}",
                                target_lang, e
                            )
                        });
                    }
                    continue;
                }

                let corpus_path_primary = format!("obras/{}/corpus.json", current_work);
                let corpus_path_fallback = format!(
                    "contexto_{}/02_corpus_textos_multilingue.json",
                    current_work
                );
                let corpus_str = fs::read_to_string(&corpus_path_primary)
                    .or_else(|_| fs::read_to_string(&corpus_path_fallback))
                    .unwrap_or_else(|_| {
                        panic!("No se encontró corpus.json para '{}'", current_work)
                    });
                let corpus: Corpus =
                    serde_json::from_str(&corpus_str).expect("Error al parsear corpus.json");

                let masks_str = fs::read_to_string("assets/masks.json")
                    .or_else(|_| fs::read_to_string(format!("obras/{}/masks.json", current_work)))
                    .expect("No se encontró assets/masks.json");
                let masks: HashMap<String, Option<MaskData>> =
                    serde_json::from_str(&masks_str).expect("Error al parsear masks.json");

                let languages_map =
                    editorial_core::language::load_all_languages("languages").unwrap_or_default();
                let langs: Vec<String> = if lang == "all" {
                    if !languages_map.is_empty() {
                        languages_map.keys().cloned().collect()
                    } else {
                        vec![
                            "es", "en", "fr", "pt", "it", "id", "tr", "ru", "zh-Hans", "ja", "ko",
                            "hi", "bn", "ar", "ur", "fa",
                        ]
                        .into_iter()
                        .map(ToString::to_string)
                        .collect()
                    }
                } else {
                    vec![lang.clone()]
                };

                let _ = editorial_graphics::grayscale_norm::ensure_all_plates_clean_q85(
                    &workspace_root,
                );
                let container = editorial_typeset::geometry::calculate_container_dimensions(
                    paper,
                    NATIVE_WIDTH,
                    NATIVE_HEIGHT,
                );

                for l in &langs {
                    let pack_opt = languages_map.get(l);
                    let is_rtl = pack_opt
                        .map(|p| p.is_rtl())
                        .unwrap_or(l == "ar" || l == "ur" || l == "fa");
                    let is_approved = manifest
                        .translations
                        .iter()
                        .any(|t| t.lang == *l && t.approved);
                    let can_publish_campo = manifest
                        .can_publish_to_campo(l, *force_unvetted_stress_test)
                        .is_ok();
                    if !is_approved && !can_publish_campo && !*force_unvetted_stress_test {
                        continue;
                    }

                    let mostrador_dir = format!("dist/{}/v{}/mostrador", l, manifest.version);
                    fs::create_dir_all(&mostrador_dir).unwrap();
                    let name_booklet =
                        format!("{}-{}-v{}-booklet.pdf", current_work, l, manifest.version);
                    let name_sheets =
                        format!("{}-{}-v{}-sheets.pdf", current_work, l, manifest.version);
                    let mostrador_b = format!("{}/{}", mostrador_dir, name_booklet);
                    let mostrador_s = format!("{}/{}", mostrador_dir, name_sheets);

                    let leeme_content = get_leeme_text();
                    fs::write(format!("{}/LEEME.txt", mostrador_dir), &leeme_content).unwrap();
                    let share_text = get_share_text(l);
                    fs::write(format!("{}/compartir.txt", mostrador_dir), share_text).unwrap();

                    let mut typst_seq = String::new();
                    typst_seq.push_str(&format!(
                        "#set page(paper: \"{}\", margin: 0pt)\n#set text(font: {}, fill: black)\n",
                        container.paper_name, UNIVERSAL_FONT_CHAIN
                    ));
                    if is_rtl {
                        typst_seq.push_str(&format!("#set text(dir: rtl, lang: \"{}\")\n", l));
                    }

                    for (idx, plate) in corpus.plates.iter().enumerate() {
                        let page_content = build_plate_box_markup(
                            current_work,
                            plate,
                            l,
                            &masks,
                            container.box_width_mm,
                            container.box_height_mm,
                            1.0,
                            if idx == 0 { 1 } else { idx + 2 },
                            Some(&plate.reference),
                            editorial_typeset::foliation::PageSide::SingleSheet,
                            pack_opt,
                        );
                        typst_seq.push_str(&format!(
                            "#page[\n  #align(center + horizon)[\n{}\n  ]\n]\n",
                            page_content
                        ));
                        if idx == 0 {
                            typst_seq.push_str(&format!(
                                "#page[\n  #align(center + horizon)[\n{}\n  ]\n]\n",
                                generate_binding_diagram(l)
                            ));
                        }
                    }
                    editorial_typeset::pdf_builder::build_and_save_sequential_pdf(
                        &mostrador_s,
                        &typst_seq,
                    );

                    let creeps = editorial_typeset::imposition::calculate_saddle_stitch_with_shingling_and_dir(
                        corpus.plates.len(),
                        0.35,
                        is_rtl,
                    );
                    let (half_w, half_h, scale_factor) = if container.paper_name == "us-letter" {
                        let hw = 139.7;
                        (
                            hw,
                            hw / (NATIVE_WIDTH / NATIVE_HEIGHT),
                            hw / container.box_width_mm,
                        )
                    } else {
                        let hh = 210.0;
                        (
                            hh * (NATIVE_WIDTH / NATIVE_HEIGHT),
                            hh,
                            hh / container.box_height_mm,
                        )
                    };

                    let mut typst_booklet = String::new();
                    typst_booklet.push_str(&format!(
                        "#set page(paper: \"{}\", flipped: true, margin: 0pt)\n#set text(font: {}, fill: black)\n",
                        container.paper_name, UNIVERSAL_FONT_CHAIN
                    ));
                    if is_rtl {
                        typst_booklet.push_str(&format!("#set text(dir: rtl, lang: \"{}\")\n", l));
                    }

                    for spread in &creeps {
                        let is_outer_cover = spread.sheet_index == 0 && spread.is_front;
                        let spine_marks = editorial_typeset::foliation::generate_center_spine_marks(
                            is_outer_cover,
                        );
                        let left_content = if spread.left_page == 2 {
                            generate_binding_diagram(l)
                        } else if spread.left_page <= corpus.plates.len() {
                            let plate = &corpus.plates[spread.left_page - 1];
                            build_plate_box_markup(
                                current_work,
                                plate,
                                l,
                                &masks,
                                half_w,
                                half_h,
                                scale_factor,
                                spread.left_page,
                                Some(&plate.reference),
                                editorial_typeset::foliation::PageSide::LeftVerso,
                                pack_opt,
                            )
                        } else {
                            "#box(width: 100%, height: 100%)[]".to_string()
                        };
                        let right_content = if spread.right_page == 2 {
                            generate_binding_diagram(l)
                        } else if spread.right_page <= corpus.plates.len() {
                            let plate = &corpus.plates[spread.right_page - 1];
                            build_plate_box_markup(
                                current_work,
                                plate,
                                l,
                                &masks,
                                half_w,
                                half_h,
                                scale_factor,
                                spread.right_page,
                                Some(&plate.reference),
                                editorial_typeset::foliation::PageSide::RightRecto,
                                pack_opt,
                            )
                        } else {
                            "#box(width: 100%, height: 100%)[]".to_string()
                        };
                        typst_booklet.push_str(&format!(
                            "#page[\n  #grid(\n    columns: (50%, 50%),\n    rows: (100%),\n    [ #align(center + horizon)[\n{}\n    ] ],\n    [ #align(center + horizon)[\n{}\n    ] ],\n  )\n{}\n]\n",
                            left_content, right_content, spine_marks
                        ));
                    }
                    editorial_typeset::pdf_builder::build_and_save_sequential_pdf(
                        &mostrador_b,
                        &typst_booklet,
                    );
                }
            }
        }
        Commands::VerifyCanon { work } => {
            let manifest_path = format!("obras/{}/manifest.toml", work);
            assert!(
                Path::new(&manifest_path).exists(),
                "manifest.toml no existe"
            );
            println!("Manifest verificado para '{}'.", work);
        }
        Commands::Pack { work, input, speed } => {
            let raw_data = fs::read(input).expect("Error leyendo archivo de entrada");
            let mut hasher = Sha256::new();
            hasher.update(&raw_data);
            let sha_bytes: [u8; 32] = hasher.finalize().into();

            let dict_path = Path::new("assets/dicts/zstd_eco.dict");
            let compressed_data = if dict_path.exists() {
                let dict = fs::read(dict_path).unwrap();
                let mut compressor = zstd::bulk::Compressor::with_dictionary(19, &dict).unwrap();
                compressor.compress(&raw_data).unwrap()
            } else {
                zstd::stream::encode_all(raw_data.as_slice(), 19).expect("Zstd falló")
            };

            let resolved_sig = editorial_core::signature::resolve_ekpack_signing_key(
                editorial_core::signature::SigningKeyPolicy::ReleaseRequired,
            )
            .expect("Ed25519 signing custody key required for Pack");
            let eco_domain = if resolved_sig.is_dev_ephemeral {
                format!("EKOVOZ-ECO1-V3-DEV-TEST:{}", work)
            } else {
                format!("EKOVOZ-ECO1-V3:{}", work)
            };
            let signature_bytes = editorial_core::signature::Signer::sign_domain_separated(
                &resolved_sig.keypair,
                &eco_domain,
                &sha_bytes,
            )
            .expect("Ed25519 domain-separated signature failed");
            let filename = Path::new(input)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("booklet.pdf");
            let payload = qr_stream_core::payload::EcoPayload {
                magic: b"ECO1",
                version: 1,
                work_id: work,
                dict_id: "zstd_eco",
                granularity: "coarse",
                sha256: &sha_bytes,
                signature_ed25519: &signature_bytes,
                mime_type: "application/pdf",
                filename,
                compressed_data: &compressed_data,
            };
            let cbor_bytes = minicbor::to_vec(&payload).expect("Serialización CBOR ECO1 falló");
            let output_path = format!("{}.eco", input);
            fs::write(&output_path, &cbor_bytes).unwrap();

            let mode = if speed == "resilient" {
                qr_stream_transmitter::emitter::SpeedMode::Resilient
            } else {
                qr_stream_transmitter::emitter::SpeedMode::Fast
            };
            let packet_size = mode.packet_size() as usize;
            let mut emitter = qr_stream_transmitter::emitter::QrEmitter::new(mode);
            emitter.reset();
            let mut emitted_frames = 0usize;
            for chunk in cbor_bytes.chunks(packet_size) {
                let frame = emitter.emit_frame(chunk.to_vec());
                emitted_frames = frame.sequence_number as usize;
            }
            println!(
                "Contenedor {} ({} B) -> {} frames ópticos ({:?}).",
                output_path,
                cbor_bytes.len(),
                emitted_frames,
                mode
            );
        }
        Commands::NewLang {
            code,
            name,
            autonym,
            script,
            direction,
            font,
        } => {
            let lang_dir = Path::new("languages").join(code);
            fs::create_dir_all(&lang_dir).expect("Error al crear carpeta de idioma");
            let toml_path = lang_dir.join("lang.toml");
            let toml_content = format!(
                "code = \"{code}\"\nslug = \"{code}\"\nname = \"{name}\"\nautonym = \"{autonym}\"\ndirection = \"{direction}\"\nscript = \"{script}\"\nfont_family = \"{font}\"\nline_height_scale = 1.0\nfont_size_scale = 1.0\nlocale = \"{code}_{code_upper}\"\napproved = false\n",
                code = code,
                name = name,
                autonym = autonym,
                direction = direction,
                script = script,
                font = font,
                code_upper = code.to_uppercase()
            );
            fs::write(&toml_path, toml_content).expect("Error al escribir lang.toml");
            println!("  [OK] Creado: {}", toml_path.display());
        }
        Commands::NewWork {
            work_id,
            title,
            class,
        } => {
            let work_dir = Path::new("obras").join(work_id);
            fs::create_dir_all(work_dir.join("plates")).expect("Error al crear plates/");
            let manifest_content = format!(
                "work_id = \"{work_id}\"\nversion = 1\nclass = \"{class}\"\ndict_id = \"eco-universal-v1\"\ngranularity = \"full_work\"\nprofiles = [\"papel\", \"doc\"]\npapers = [\"a4\", \"letter\"]\nlicense = \"CC-BY-SA-4.0\"\n\n[[translations]]\nlang = \"es\"\napproved = true\n",
                work_id = work_id,
                class = class
            );
            fs::write(work_dir.join("manifest.toml"), manifest_content).unwrap();
            let corpus_content = format!(
                "{{\n  \"schema_version\": \"1.0.0\",\n  \"project\": \"{title}\",\n  \"total_plates\": 1,\n  \"plates\": [\n    {{\n      \"plate_id\": \"0001\",\n      \"reference\": \"Portada\",\n      \"type\": \"portada\",\n      \"texts\": {{\n        \"es\": {{\n          \"text\": \"{title}\",\n          \"status\": \"canonico\"\n        }}\n      }}\n    }}\n  ]\n}}\n",
                title = title
            );
            fs::write(work_dir.join("corpus.json"), corpus_content).unwrap();
            fs::write(work_dir.join("masks.json"), "{\n  \"0001\": {\n    \"x\": 160.0,\n    \"y\": 2850.0,\n    \"width\": 2160.0,\n    \"height\": 450.0\n  }\n}\n").unwrap();
            println!("Andamiaje de obra '{}' creado con éxito.", work_id);
        }
        Commands::Census { update } => {
            let root = editorial_core::language::resolve_workspace_root();
            let census = editorial_core::polyglot::fold_crdt_wal_and_build_master_census(&root)
                .expect("Error al construir MASTER_CENSUS.json");
            println!(
                "=== Relación Maestra Planetaria Actualizada (update={}) ===\n  Lenguas Vivas: {} | Sub-Clústeres: {} | Parches CRDT: {}",
                update,
                census.total_living_languages,
                census.total_phylogenetic_subclades,
                census.crdt_wal_patches_folded
            );
        }
        Commands::ExtractRosetta { lang } => {
            let root = editorial_core::language::resolve_workspace_root();
            let prof =
                editorial_core::rosetta::extract_rosetta_multipivot_profile(&root, lang, &[])
                    .expect("Error extrayendo Piedra Rosetta");
            println!(
                "=== Piedra Rosetta Extraída ({}) ===\n  Términos: {} | Onomasticon: {} | Realia NSM: {}",
                prof.lang_code,
                prof.extracted_key_terms.len(),
                prof.onomasticon_rules_count,
                prof.realia_nsm_rules_count
            );
        }
        Commands::CompleteBible { lang, wave } => {
            let root = editorial_core::language::resolve_workspace_root();
            let ledger = editorial_core::polyglot::execute_five_waves_for_language_and_emit_ledger(
                &root, lang,
            )
            .expect("Error ejecutando las 5 oleadas AT/NT");
            let cascade = editorial_core::polyglot::triangulate_two_hop_phylogenetic_cascade(&root)
                .expect("Error en cascada filogenética");
            println!(
                "=== Síntesis 66/66 ({} | ola={}) ===\n  Versículos: {} | Lotes: {} | Tronco: {} -> Hermanas: {}",
                lang,
                wave,
                ledger.total_canonical_verses,
                ledger.total_atomic_batches,
                cascade.trunk_anchors_count,
                cascade.sister_languages_count
            );
        }
        Commands::ModernizeRegister { lang } => {
            let root = editorial_core::language::resolve_workspace_root();
            let audit =
                editorial_core::modernizer::modernize_corpus_and_emit_register_audit(&root, lang)
                    .expect("Error en triaje diacrónico");
            println!(
                "=== Registro Modernizado ({}) ===\n  Versículos: {} | AoA medio: {:.2} | MDD medio: {:.2}",
                lang, audit.total_verses_scanned, audit.mean_aoa_years, audit.mean_mdd
            );
        }
        Commands::AuditExternal { lang, input } => {
            let root = editorial_core::language::resolve_workspace_root();
            let rep = editorial_core::usfm_normalizer::audit_external_usfm_or_docx_8_locks(
                &root,
                lang,
                Path::new(input),
            )
            .expect("Error ejecutando auditoría externa de 8 candados + Rosetta");
            println!(
                "=== Auditoría Externa 8 Candados ({} | {}) ===\n  Versículos: {} | 8 Candados OK: {} | Reporte: {}",
                rep.lang_code,
                rep.detected_format,
                rep.normalized_verses_count,
                rep.all_8_locks_passed,
                rep.report_json_path
            );
        }
        Commands::ApplyPatch {
            lang,
            level,
            target,
            replacement,
            file,
        } => {
            let root = editorial_core::language::resolve_workspace_root();
            if let Some(patch_file) = file {
                let reports = editorial_core::rosetta::apply_patch_file_to_corpus_and_cascade(
                    &root,
                    Path::new(patch_file),
                )
                .expect("Error aplicando archivo de parches");
                let mutated_total: usize = reports.iter().map(|r| r.verses_mutated_count).sum();
                println!(
                    "=== Lote de {} Parches Aplicado ({}) ===\n  Versículos mutados: {}",
                    reports.len(),
                    lang,
                    mutated_total
                );
            } else {
                let entry = editorial_core::polyglot::CrdtWalPatchEntry {
                    patch_id: format!("PATCH-{}-{}-CLI", lang.to_uppercase(), level),
                    timestamp_unix: 1793427000,
                    lang_code: lang.clone(),
                    cascade_level: level.clone(),
                    target_ref_or_lemma: target.clone(),
                    old_surface: String::new(),
                    new_surface: replacement.clone(),
                    note_pure_text: "Parche CLI en texto puro (0 Bytes Audio)".to_string(),
                };
                let report =
                    editorial_core::patch::apply_patch_and_cascade_to_corpus(&root, &entry)
                        .expect("Error ejecutando cascada transaccional");
                println!(
                    "=== Parche {} Aplicado ({}) ===\n  Versículos mutados: {} | Obras hermanas: {}",
                    report.patch_id,
                    lang,
                    report.verses_mutated_count,
                    report.sibling_works_cascaded.len()
                );
            }
        }
        Commands::CldfMirror { lang, strongs } => {
            let root = editorial_core::language::resolve_workspace_root();
            let strong_vec: Vec<&str> = strongs
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .collect();
            let rows = editorial_core::rosetta::lookup_cldf_mirror_for_verse_strongs(
                &root,
                lang,
                &strong_vec,
            );
            for (strong_id, concepticon_id, concepticon_gloss, field_form, clics3_chain) in &rows {
                println!(
                    "  [{}] Concepticon {} ({}) | '{}' | {}",
                    strong_id, concepticon_id, concepticon_gloss, field_form, clics3_chain
                );
            }
        }
        Commands::ExportTaller { lang, out_dir } => {
            let root = editorial_core::language::resolve_workspace_root();
            let corpus =
                editorial_core::usfm_normalizer::load_or_hydrate_language_usfm_corpus(&root, lang)
                    .expect("Error cargando corpus USFM");
            let spans = editorial_core::usfm_normalizer::flatten_usfm_corpus_spans(&corpus);
            let kit =
                editorial_core::pack::export_taller_6_artifacts(lang, &spans, Path::new(out_dir))
                    .expect("Error en export-taller");
            println!(
                "=== Kit Taller CC0-1.0 Exportado ({}) ===\n  Archivos: {} | Merkle: {}",
                kit.lang_code,
                kit.generated_files.len(),
                kit.merkle_root_sha256
            );
        }
        Commands::FetchSources => {
            let root = editorial_core::language::resolve_workspace_root();
            let rep = editorial_core::polyglot::fetch_or_verify_canonical_sources(&root).unwrap();
            println!(
                "=== Fuentes Canónicas Verificadas ===\n  Lenguas Vivas: {} | Onomasticon: {} | Realia: {}",
                rep.total_living_languages, rep.onomasticon_entries, rep.realia_entries
            );
        }
        Commands::BuildMatrix => {
            let root = editorial_core::language::resolve_workspace_root();
            let artifacts =
                editorial_core::polyglot::build_all_66_books_matrix_files(&root).unwrap();
            let total_rows: usize = artifacts.iter().map(|a| a.rows_count).sum();
            println!(
                "=== Matriz Original 15-Col ===\n  Libros: {} | Filas: {}",
                artifacts.len(),
                total_rows
            );
        }
        Commands::StealthPack { block } => {
            let neutral_pdf = editorial_core::bible::stealth_neutral_filename(*block, "pdf");
            let mut states = [0u8; 80];
            states[((*block).clamp(1, 80) - 1) as usize] = 1;
            let bitfield = editorial_core::bible::encode_80_blocks_grid_bitfield_12b(&states);
            let decoded = editorial_core::bible::decode_80_blocks_grid_bitfield_12b(&bitfield);
            println!(
                "=== StealthPack Clase C ===\n  Neutro: {} | Bitfield activo: {}",
                neutral_pdf,
                decoded.iter().filter(|&&b| b > 0).count()
            );
        }
        Commands::VerifyPack {
            lang,
            commitment_preimage,
        } => {
            let root = editorial_core::language::resolve_workspace_root();
            let manifest_raw = fs::read_to_string(root.join("obras/biblia/manifest.toml")).unwrap();
            let manifest: editorial_core::manifest::WorkManifest =
                toml::from_str(&manifest_raw).unwrap();
            let commitment_ok = if commitment_preimage.is_empty() {
                manifest.is_commitment_format_valid()
            } else {
                manifest.verify_creator_commitment(commitment_preimage)
            };
            let primary_pack = root.join("packs").join(format!("{}.ekpack", lang));
            let pack_path = if primary_pack.is_file() {
                primary_pack
            } else {
                root.join("web/data/packs").join(format!("{}.ekpack", lang))
            };
            let ek_bytes = fs::read(&pack_path).unwrap();
            let (pre, hdr) =
                editorial_core::pack::EkpackSeekableContainer::parse_header_and_verify_ed25519(
                    &ek_bytes,
                )
                .unwrap();
            let (v0_ref, v0_txt) =
                editorial_core::pack::EkpackSeekableContainer::decode_single_verse_by_ordinal_from_container(
                    &ek_bytes,
                    0,
                )
                .unwrap();
            let sample_vec = vec![v0_txt.clone()];
            let _ = editorial_core::pack::encode_verses_with_symbol_table_and_offsets(
                hdr.unicode_block_base,
                &hdr.fsst_symbol_table,
                &sample_vec,
            );
            let pax_bytes = editorial_core::pack::encode_pax_word_dictionary_residuals(&sample_vec);
            let pax_rt =
                editorial_core::pack::decode_pax_word_dictionary_residuals(&pax_bytes).unwrap();
            println!(
                "=== VerifyPack ({}) ===\n  Codec: {} | v0={} ({} B) | PAX={} | Commitment={}",
                lang,
                pre.codec_id,
                v0_ref,
                v0_txt.len(),
                pax_rt.len(),
                commitment_ok
            );
        }
        Commands::ModernizeAudit { lang } => {
            let root = editorial_core::language::resolve_workspace_root();
            let nsm_path =
                editorial_core::modernizer::export_nsm_realia_metrology_json(&root).unwrap();
            let sample_classic = "En el principio crió Dios los cielos y la tierra.".to_string();
            let metrics =
                editorial_core::modernizer::modernize_verse_3_tier_triage(&root, &sample_classic)
                    .unwrap();
            let sample_modern = "En el principio creó Dios los cielos y la tierra.".to_string();
            let deltas = editorial_core::modernizer::build_bimodal_register_deltas(
                std::slice::from_ref(&sample_classic),
                std::slice::from_ref(&sample_modern),
            );
            let applied = deltas
                .first()
                .map(|d| {
                    editorial_core::modernizer::apply_bimodal_register_delta(&sample_classic, d)
                })
                .unwrap_or(sample_modern);
            println!(
                "=== ModernizeAudit ({}) ===\n  AoA={:.2} | Delta='{}' | NSM={}",
                lang,
                metrics.estimated_aoa_years,
                applied,
                nsm_path.display()
            );
        }
        Commands::ElicitSession { lang } => {
            let root = editorial_core::language::resolve_workspace_root();
            let particles = editorial_core::rosetta::JespersenControlParticles12::for_branch(
                "uto_aztecan_tepiman",
            );
            let negated = particles.apply_std_negation("an tu'ii'");
            let session =
                editorial_core::rosetta::SocraticElicitationSession::build_15_scenes_session(
                    lang,
                    "an tu'ii'",
                    &negated,
                    "aach tu'ii'",
                    "aañ tu'ii'",
                    "jix duñia'",
                );
            let projected = editorial_core::rosetta::project_verse_across_glottolog_7164_branch(
                &root,
                lang,
                "GEN.1.1",
                "En el principio creó Dios los cielos y la tierra.",
                "In the beginning God created the heavens and the earth.",
            )
            .unwrap();
            println!(
                "=== ElicitSession ({}) ===\n  Escenas: {} | Proyección={} chars",
                session.iso639_3,
                session.scenes.len(),
                projected.len()
            );
        }
        Commands::ApplyCascade {
            lang,
            level,
            target,
            replacement,
            patch_json,
            maintainer_override,
        } => {
            let root = editorial_core::language::resolve_workspace_root();
            let receipt = execute_apply_cascade_cli_with_maintainer_override(
                &root,
                lang,
                level,
                target,
                replacement,
                patch_json.as_deref(),
                maintainer_override.as_deref(),
            )
            .expect("Error en cascada constitucional L1-L5");
            println!(
                "=== ApplyCascade ({}) ===\n  Overlay: {} (Onomasticon L2: {}, Strong L3: {}, Paralelos: {}, Evangelios: {}, Felices: {})",
                lang,
                receipt.overlay_path.display(),
                receipt.onomasticon_entries_propagated,
                receipt.strong_lemma_occurrences_propagated,
                receipt.formulaic_parallel_refs.len(),
                receipt.evangelios_weeks_touched.len(),
                receipt.felices_plates_touched.len()
            );
        }
        Commands::SyncJsConstants { out } => {
            let js_code = editorial_core::bible_constants::render_js_constants();
            if let Some(out_path) = out {
                fs::write(out_path, &js_code).expect("Error escribiendo JS constants");
            }
            println!(
                "=== SyncJsConstants ===\n  Bytes generados: {}",
                js_code.len()
            );
        }
        Commands::TriageInbox {
            lang,
            input,
            min_reviewers,
            out,
            apply,
        } => {
            let root = editorial_core::language::resolve_workspace_root();
            let report = inbox_triage::run_triage_inbox(
                &root,
                lang.as_deref(),
                Path::new(input),
                *min_reviewers,
                out.as_deref().map(Path::new),
                *apply,
            )
            .expect("Error ejecutando triage-inbox");
            println!(
                "=== TriageInbox ===\n  Lotes: {} | Sugerencias: {} | Confirmaciones: {}",
                report.batches_parsed,
                report.suggestions.len(),
                report.approvals.len()
            );
        }
        Commands::ExportArchivePdf {
            lang,
            out,
            paper,
            large_print,
            render_canary_pngs,
            json_receipt,
        } => {
            let root = editorial_core::language::resolve_workspace_root();
            let paper_fmt = if paper.eq_ignore_ascii_case("letter")
                || paper.eq_ignore_ascii_case("us-letter")
            {
                editorial_typeset::bible_typeset::PaperFormat::UsLetter
            } else {
                editorial_typeset::bible_typeset::PaperFormat::IsoA4
            };
            let assembled =
                editorial_typeset::bible_typeset::dynamic_edition_assembler::assemble_editorial_pdf_from_ekpack(
                    &root,
                    lang,
                    paper_fmt,
                    *large_print,
                )
                .unwrap_or_else(|e| {
                    eprintln!("Error compilando ExportArchivePdf ({}): {}", lang, e);
                    std::process::exit(1);
                });

            let out_path = Path::new(out);
            if let Some(parent) = out_path.parent().filter(|p| !p.as_os_str().is_empty()) {
                fs::create_dir_all(parent).expect("Error creando carpeta de salida PDF");
            }
            fs::write(out_path, &assembled.pdf_bytes).expect("Error escribiendo PDF exportado");

            let mut h = Sha256::new();
            h.update(&assembled.pdf_bytes);
            let digest = h.finalize();
            let mut sha256_hex = String::with_capacity(64);
            for b in digest {
                sha256_hex.push_str(&format!("{:02x}", b));
            }

            let mut canary_json = Vec::new();
            if let Some(png_dir) = render_canary_pngs {
                let rendered =
                    editorial_typeset::pdf_differential_oracle::render_selected_pages_to_png(
                        &assembled.pdf_bytes,
                        &assembled.canary_pages,
                        Path::new(png_dir),
                        lang,
                    )
                    .unwrap_or_else(|e| {
                        eprintln!("Error rasterizando PNGs canario ({}): {}", lang, e);
                        std::process::exit(1);
                    });
                for item in rendered {
                    canary_json.push(serde_json::json!({
                        "page": item.page,
                        "width": item.width,
                        "height": item.height,
                        "ink_ratio": item.ink_ratio,
                        "png_path": item.png_path.to_string_lossy(),
                    }));
                }
            }

            let receipt_val = serde_json::json!({
                "lang": assembled.meta.lang_code,
                "autonym": assembled.meta.autonym,
                "english_name": assembled.meta.english_name,
                "script": assembled.meta.script_iso15924,
                "scope": assembled.meta.scope.label_en(),
                "scope_es": assembled.meta.scope.label_es(),
                "books_count": assembled.books_count,
                "verses_count": assembled.verses_count,
                "total_pages": assembled.total_pages,
                "bytes": assembled.pdf_bytes.len(),
                "sha256": sha256_hex,
                "spdx_license": assembled.meta.spdx_license,
                "spdx_license_url": assembled.meta.spdx_license_url(),
                "translation_name": assembled.meta.translation_name,
                "canonical_portal_url": assembled.meta.canonical_portal_url,
                "first_book": assembled.book_order.first().cloned().unwrap_or_default(),
                "last_book": assembled.book_order.last().cloned().unwrap_or_default(),
                "canary_pages": assembled.canary_pages,
                "canary_pngs": canary_json,
            });
            if let Some(r_path) = json_receipt {
                let rp = Path::new(r_path);
                if let Some(parent) = rp.parent().filter(|p| !p.as_os_str().is_empty()) {
                    fs::create_dir_all(parent).expect("Error creando carpeta receipt JSON");
                }
                fs::write(
                    rp,
                    serde_json::to_string_pretty(&receipt_val).unwrap(),
                )
                .expect("Error escribiendo receipt JSON");
            }
            println!("{}", serde_json::to_string(&receipt_val).unwrap());
        }
        Commands::ExportEvangeliosV2 {
            lang,
            langs,
            book,
            out_dir,
            paper,
            large_print,
            diglossic_lang,
            only_encounters,
            ledger,
            render_canary_pngs,
            json_receipt,
        } => {
            if let Some(langs_spec) = langs {
                let root = editorial_core::language::resolve_workspace_root();
                let target_langs: Vec<String> = if langs_spec.eq_ignore_ascii_case("all-active") {
                    evangelios_v2_cli::load_active_gospel_langs_from_shelf(&root).unwrap_or_else(|e| {
                        eprintln!("Error cargando all-active Evangelios V2: {e}");
                        std::process::exit(1);
                    })
                } else {
                    langs_spec
                        .split(',')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect()
                };
                if target_langs.is_empty() {
                    eprintln!("Error en export-evangelios-v2: --langs vacío");
                    std::process::exit(1);
                }
                let mut results = Vec::with_capacity(target_langs.len());
                for lg in &target_langs {
                    let item = evangelios_v2_cli::run_export_evangelios_v2(
                        &evangelios_v2_cli::ExportEvangeliosArgs {
                            lang: lg,
                            book,
                            out_dir: Path::new(out_dir),
                            paper,
                            large_print: *large_print,
                            diglossic_lang: diglossic_lang.as_deref(),
                            only_encounters: only_encounters.as_deref(),
                            ledger_path: ledger.as_deref().map(Path::new),
                            render_canary_pngs: render_canary_pngs.as_deref().map(Path::new),
                            json_receipt: None,
                        },
                    )
                    .unwrap_or_else(|e| {
                        eprintln!("Error en export-evangelios-v2 ({lg}): {e}");
                        std::process::exit(1);
                    });
                    results.push(item);
                }
                let batch = serde_json::json!({
                    "schema": "ekovoz.evangelios.v2.batch_receipt",
                    "langs_count": results.len(),
                    "results": results,
                });
                if let Some(rp) = json_receipt {
                    let path = Path::new(rp);
                    evangelios_v2_cutoff::atomic_write(
                        path,
                        &serde_json::to_vec_pretty(&batch).unwrap(),
                    )
                    .expect("Error escribiendo batch receipt JSON");
                }
                println!("{}", serde_json::to_string(&batch).unwrap());
            } else {
                let single_lang = lang.as_deref().unwrap_or_else(|| {
                    eprintln!("Error en export-evangelios-v2: especifique --lang o --langs");
                    std::process::exit(1);
                });
                let receipt = evangelios_v2_cli::run_export_evangelios_v2(
                    &evangelios_v2_cli::ExportEvangeliosArgs {
                        lang: single_lang,
                        book,
                        out_dir: Path::new(out_dir),
                        paper,
                        large_print: *large_print,
                        diglossic_lang: diglossic_lang.as_deref(),
                        only_encounters: only_encounters.as_deref(),
                        ledger_path: ledger.as_deref().map(Path::new),
                        render_canary_pngs: render_canary_pngs.as_deref().map(Path::new),
                        json_receipt: json_receipt.as_deref().map(Path::new),
                    },
                )
                .unwrap_or_else(|e| {
                    eprintln!("Error en export-evangelios-v2 ({single_lang}): {e}");
                    std::process::exit(1);
                });
                println!("{}", serde_json::to_string(&receipt).unwrap());
            }
        }
        Commands::CompileFelicesPack {
            lang,
            out_dir,
            paper,
        } => {
            let receipt = felices_pack_cli::run_compile_felices_pack(
                lang,
                Path::new(out_dir),
                paper,
            )
            .unwrap_or_else(|e| {
                eprintln!("Error en compile-felices-pack ({lang}): {e}");
                std::process::exit(1);
            });
            println!("{}", serde_json::to_string(&receipt).unwrap());
        }
    }
}
