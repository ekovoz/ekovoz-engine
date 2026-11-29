use minicbor::{Decode, Encode};

#[derive(Debug, Encode, Decode)]
pub struct EcoPayload<'a> {
    #[b(0)]
    #[cbor(with = "minicbor::bytes")]
    pub magic: &'a [u8], // b"ECO1"

    #[n(1)]
    pub version: u32,

    #[n(2)]
    pub work_id: &'a str,

    #[n(3)]
    pub dict_id: &'a str,

    #[n(4)]
    pub granularity: &'a str,

    #[b(5)]
    #[cbor(with = "minicbor::bytes")]
    pub sha256: &'a [u8],

    #[b(6)]
    #[cbor(with = "minicbor::bytes")]
    pub signature_ed25519: &'a [u8],

    #[n(7)]
    pub mime_type: &'a str,

    #[n(8)]
    pub filename: &'a str,

    #[b(9)]
    #[cbor(with = "minicbor::bytes")]
    pub compressed_data: &'a [u8],
}


