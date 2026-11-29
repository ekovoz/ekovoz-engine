/// Modo de velocidad para la transmisión óptica en bucle
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpeedMode {
    /// QR v12 L (65x65 módulos) a 10 FPS para pantallas modernas y cámaras decentes
    Fast,
    /// QR v9 L (53x53 módulos) a 6 FPS para pantallas de bajo contraste o cámaras lentas en campo
    Resilient,
}

impl SpeedMode {
    pub fn fps(&self) -> u32 {
        match self {
            SpeedMode::Fast => 10,
            SpeedMode::Resilient => 6,
        }
    }

    pub fn packet_size(&self) -> u16 {
        match self {
            SpeedMode::Fast => 300, // Bytes por frame para v12 L
            SpeedMode::Resilient => 150, // Bytes por frame para v9 L
        }
    }

    pub fn interval_ms(&self) -> u64 {
        1000 / self.fps() as u64
    }
}

/// Metadatos de un frame transmitido por luz
#[derive(Debug, Clone, PartialEq)]
pub struct TransmitterFrame {
    /// Índice secuencial del frame
    pub sequence_number: u64,
    /// Testigo de paridad alternante (true/false) para evitar lecturas duplicadas por ghosting de pantalla
    pub parity_witness: bool,
    /// Carga binaria del paquete (RaptorQ / CBOR)
    pub payload: Vec<u8>,
}

/// Emisor de secuencias QR animadas para transporte sin conexión
pub struct QrEmitter {
    pub mode: SpeedMode,
    parity_state: bool,
    frame_counter: u64,
}

impl QrEmitter {
    pub fn new(mode: SpeedMode) -> Self {
        Self {
            mode,
            parity_state: false,
            frame_counter: 0,
        }
    }

    /// Empaqueta una porción de datos en un frame óptico con su testigo de paridad
    pub fn emit_frame(&mut self, payload: Vec<u8>) -> TransmitterFrame {
        self.frame_counter += 1;
        self.parity_state = !self.parity_state;

        TransmitterFrame {
            sequence_number: self.frame_counter,
            parity_witness: self.parity_state,
            payload,
        }
    }

    /// Reinicia el contador de frames y el testigo de paridad
    pub fn reset(&mut self) {
        self.frame_counter = 0;
        self.parity_state = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_speed_mode_parameters() {
        let fast = SpeedMode::Fast;
        assert_eq!(fast.fps(), 10);
        assert_eq!(fast.packet_size(), 300);
        assert_eq!(fast.interval_ms(), 100);

        let resilient = SpeedMode::Resilient;
        assert_eq!(resilient.fps(), 6);
        assert_eq!(resilient.packet_size(), 150);
        assert_eq!(resilient.interval_ms(), 166);
    }

    #[test]
    fn test_parity_witness_alternation() {
        let mut emitter = QrEmitter::new(SpeedMode::Fast);
        
        let f1 = emitter.emit_frame(vec![1, 2, 3]);
        assert_eq!(f1.sequence_number, 1);
        assert!(f1.parity_witness);

        let f2 = emitter.emit_frame(vec![4, 5, 6]);
        assert_eq!(f2.sequence_number, 2);
        assert!(!f2.parity_witness, "El testigo de paridad debe alternar para evitar ghosting");

        let f3 = emitter.emit_frame(vec![7, 8, 9]);
        assert_eq!(f3.sequence_number, 3);
        assert!(f3.parity_witness);

        emitter.reset();
        let f_after_reset = emitter.emit_frame(vec![10]);
        assert_eq!(f_after_reset.sequence_number, 1);
        assert!(f_after_reset.parity_witness);
    }
}
