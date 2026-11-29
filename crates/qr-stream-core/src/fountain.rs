use raptorq::{Decoder, Encoder, EncodingPacket, ObjectTransmissionInformation};

/// Límite máximo de símbolos fuente por sub-bloque para decodificación por Peeling O(K) (Decisión 46C).
pub const MAX_SOURCE_SYMBOLS_PER_SUBBLOCK_K: usize = 50;
/// Tamaño máximo de sub-bloque autónomo (<= 15 KB — Decisión 46C).
pub const MAX_SUBBLOCK_BYTES: usize = 15_000;

#[derive(Debug, Clone)]
pub struct PeelingSubBlock {
    pub subblock_index: usize,
    pub source_symbols_k: usize,
    pub subblock_len_bytes: usize,
    pub config: ObjectTransmissionInformation,
    pub packets: Vec<EncodingPacket>,
}

/// Crea un codificador RaptorQ (RFC 6330) configurado con el tamaño de paquete especificado.
pub fn create_fountain_encoder(
    data: &[u8],
    packet_size: u16,
) -> (Encoder, ObjectTransmissionInformation) {
    let config = ObjectTransmissionInformation::with_defaults(data.len() as u64, packet_size);
    (Encoder::new(data, config), config)
}

/// Particiona un flujo en sub-bloques decodificables por Peeling con K <= 50 símbolos (<= 15 KB — Decisión 46C).
pub fn partition_into_peeling_subblocks(
    data: &[u8],
    symbol_size: u16,
    repair_packets_per_subblock: u32,
) -> Vec<PeelingSubBlock> {
    let max_chunk = ((symbol_size as usize) * MAX_SOURCE_SYMBOLS_PER_SUBBLOCK_K)
        .min(MAX_SUBBLOCK_BYTES)
        .max(symbol_size as usize);

    data.chunks(max_chunk)
        .enumerate()
        .map(|(idx, chunk)| {
            let k = chunk.len().div_ceil(symbol_size as usize);
            debug_assert!(k <= MAX_SOURCE_SYMBOLS_PER_SUBBLOCK_K);
            let (enc, cfg) = create_fountain_encoder(chunk, symbol_size);
            let packets = enc.get_encoded_packets(repair_packets_per_subblock);
            PeelingSubBlock {
                subblock_index: idx,
                source_symbols_k: k,
                subblock_len_bytes: chunk.len(),
                config: cfg,
                packets,
            }
        })
        .collect()
}

/// Reconstruye una secuencia de sub-bloques Peeling independientemente de pérdidas por ráfaga.
pub fn decode_peeling_subblocks(subblocks: &[PeelingSubBlock]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    for sb in subblocks {
        let mut dec = Decoder::new(sb.config);
        let mut recovered = None;
        for pkt in &sb.packets {
            if let Some(chunk) = dec.decode(pkt.clone()) {
                recovered = Some(chunk);
                break;
            }
        }
        out.extend_from_slice(&recovered?);
    }
    Some(out)
}
