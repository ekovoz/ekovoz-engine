use chrono::{DateTime, TimeZone, Utc};

/// Aplica la regla D8: Determinismo y anonimato.
/// Retorna siempre 2026-01-01T00:00:00Z independientemente de cuándo se compile.
pub fn get_canonical_timestamp() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap()
}

pub fn get_neutral_producer() -> &'static str {
    "Eco Editorial Engine v1"
}
