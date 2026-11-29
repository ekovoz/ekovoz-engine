use crate::fountain::create_fountain_encoder;
use crate::payload::EcoPayload;
use raptorq::Decoder;

#[test]
fn test_loss_resilience_raptorq_fountain() {
    // 1. Datos de prueba: simulación de un paquete PDF comprimido de 4 KB
    let mut original_data = Vec::with_capacity(4096);
    for i in 0..4096 {
        original_data.push(((i * 31 + 17) % 256) as u8);
    }

    // 2. Configuración RaptorQ (paquetes pequeños de 128 bytes para simular QR codes v9/v12)
    let packet_size = 128;
    let (encoder, config) = create_fountain_encoder(&original_data, packet_size);

    // 3. Generar paquetes con 40% de redundancia (reparación)
    // K símbolos fuente ~ 32. Con overhead generamos ~50 paquetes.
    let all_packets = encoder.get_encoded_packets(40);
    let total_generated = all_packets.len();
    assert!(total_generated > 35, "Debe generar suficientes paquetes fuente y de reparación");

    // 4. Simular canal óptico adverso: PÉRDIDA ALEATORIA DEL 35% DE LOS PAQUETES
    // (Por parpadeo de pantalla, desenfoque de cámara o movimiento del teléfono)
    let mut received_packets = Vec::new();
    for (idx, packet) in all_packets.into_iter().enumerate() {
        // Descartar cada 3er paquete (~33.3% a 35% de pérdida simulada)
        if idx % 3 != 0 {
            received_packets.push(packet);
        }
    }

    // 5. Inyectar paquetes recibidos en el decodificador RaptorQ
    let mut decoder = Decoder::new(config);
    let mut reconstructed_data = None;

    for packet in received_packets {
        if let Some(data) = decoder.decode(packet) {
            reconstructed_data = Some(data);
            break;
        }
    }

    // 6. Verificar reconstrucción matemática 100% idéntica
    assert!(
        reconstructed_data.is_some(),
        "El decodificador RaptorQ debe reconstruir la obra aún con 35% de paquetes perdidos"
    );
    assert_eq!(
        reconstructed_data.unwrap(),
        original_data,
        "Los datos reconstruidos deben coincidir byte a byte con el original"
    );
}

#[test]
fn test_cbor_ecopayload_roundtrip() {
    let dummy_sha = [0x5au8; 32];
    let dummy_sig = [0x7eu8; 64];
    let raw_pdf_sim = b"%PDF-1.4 ... editorial payload ... %%EOF";

    let payload = EcoPayload {
        magic: b"ECO1",
        version: 1,
        work_id: "felices",
        dict_id: "zstd_eco",
        granularity: "coarse",
        sha256: &dummy_sha,
        signature_ed25519: &dummy_sig,
        mime_type: "application/pdf",
        filename: "felices-es-v1-booklet.pdf",
        compressed_data: raw_pdf_sim,
    };

    let encoded = minicbor::to_vec(&payload).expect("Serialización CBOR falló");
    assert!(encoded.len() > raw_pdf_sim.len());

    let decoded: EcoPayload = minicbor::decode(&encoded).expect("Deserialización CBOR falló");
    assert_eq!(decoded.magic, b"ECO1");
    assert_eq!(decoded.version, 1);
    assert_eq!(decoded.work_id, "felices");
    assert_eq!(decoded.dict_id, "zstd_eco");
    assert_eq!(decoded.granularity, "coarse");
    assert_eq!(decoded.sha256, &dummy_sha);
    assert_eq!(decoded.signature_ed25519, &dummy_sig);
    assert_eq!(decoded.mime_type, "application/pdf");
    assert_eq!(decoded.filename, "felices-es-v1-booklet.pdf");
    assert_eq!(decoded.compressed_data, raw_pdf_sim);
}

/// @ekovoz-spec[REQ-BIB-018 | Decisión 46C | biblias.md:L1116]
#[test]
fn test_raptorq_peeling_subblocks_k50() {
    use crate::fountain::{
        decode_peeling_subblocks, partition_into_peeling_subblocks,
        MAX_SOURCE_SYMBOLS_PER_SUBBLOCK_K, MAX_SUBBLOCK_BYTES,
    };

    // Paquete de 36 KB dividido en sub-bloques autónomos con K <= 50 (<= 15 KB)
    let original: Vec<u8> = (0..36_864).map(|i| ((i * 73 + 19) & 0xFF) as u8).collect();
    let subblocks = partition_into_peeling_subblocks(&original, 256, 15);
    assert!(subblocks.len() >= 3);
    for sb in &subblocks {
        assert!(
            sb.source_symbols_k <= MAX_SOURCE_SYMBOLS_PER_SUBBLOCK_K,
            "Sub-bloque excede K <= 50: {}",
            sb.source_symbols_k
        );
        assert!(sb.subblock_len_bytes <= MAX_SUBBLOCK_BYTES);
    }

    let recovered = decode_peeling_subblocks(&subblocks).expect("Peeling debe reconstruir 100%");
    assert_eq!(recovered, original);
}
