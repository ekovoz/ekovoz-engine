use editorial_core::manifest::WorkManifest;
use sha2::{Digest, Sha256};

#[test]
fn test_provenance_manifest_deserialization_and_format_validation() {
    let toml_str = r#"
        work_id = "felices"
        version = 1
        class = "A"
        profiles = ["foto", "doc", "papel"]
        creator_commitment_hash = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        license = "CC-BY-SA-4.0"

        [[translations]]
        lang = "es"
        approved = true
    "#;

    let manifest: WorkManifest = toml::from_str(toml_str).expect("Debe deserializar manifiesto con campos de proveniencia");
    assert_eq!(manifest.work_id, "felices");
    assert_eq!(manifest.license.as_deref(), Some("CC-BY-SA-4.0"));
    assert_eq!(
        manifest.creator_commitment_hash.as_deref(),
        Some("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855")
    );
    assert!(manifest.is_commitment_format_valid());
}

#[test]
fn test_provenance_invalid_format_detection() {
    let toml_short_hash = r#"
        work_id = "test"
        version = 1
        class = "B"
        profiles = ["doc"]
        creator_commitment_hash = "abc123" # Inválido: < 64 caracteres
        translations = []
    "#;

    let manifest: WorkManifest = toml::from_str(toml_short_hash).unwrap();
    assert!(!manifest.is_commitment_format_valid());

    let toml_non_hex = r#"
        work_id = "test"
        version = 1
        class = "B"
        profiles = ["doc"]
        creator_commitment_hash = "zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz" # Inválido: no hex
        translations = []
    "#;

    let manifest_non_hex: WorkManifest = toml::from_str(toml_non_hex).unwrap();
    assert!(!manifest_non_hex.is_commitment_format_valid());
}

#[test]
fn test_provenance_cryptographic_commitment_verification() {
    // Declaración legal jurada simulada con salt criptográfico de 256 bits
    let private_affidavit = "DECLARACION_JURADA_AUTORIA_CANON_ECO_SALT_9f83ab2849e71c8491a";
    let mut hasher = Sha256::new();
    hasher.update(private_affidavit.as_bytes());
    let expected_hash = format!("{:x}", hasher.finalize());

    let toml_str = format!(
        r#"
        work_id = "felices"
        version = 1
        class = "A"
        profiles = ["foto"]
        creator_commitment_hash = "{}"
        license = "CC-BY-SA-4.0"
        translations = []
        "#,
        expected_hash
    );

    let manifest: WorkManifest = toml::from_str(&toml_str).unwrap();

    // 1. Verificación exitosa con la preimagen auténtica
    assert!(manifest.verify_creator_commitment(private_affidavit));

    // 2. Rechazo ante cualquier alteración de la preimagen
    assert!(!manifest.verify_creator_commitment("DECLARACION_ALTERADA"));
    assert!(!manifest.verify_creator_commitment("DECLARACION_JURADA_AUTORIA_CANON_ECO_SALT_9f83ab2849e71c8491b"));
}

#[test]
fn test_provenance_backward_compatibility_empty_fields() {
    let toml_legacy = r#"
        work_id = "legacy"
        version = 1
        class = "C"
        profiles = ["papel"]
        translations = []
    "#;

    let manifest: WorkManifest = toml::from_str(toml_legacy).unwrap();
    assert!(manifest.creator_commitment_hash.is_none());
    assert!(manifest.license.is_none());
    assert!(!manifest.is_commitment_format_valid());
    assert!(!manifest.verify_creator_commitment("cualquier_cosa"));
}

/// @ekovoz-spec[REQ-BIB-005 | Decisión 52C | biblias.md:L1133]
#[test]
fn test_deterministic_ed25519_rfc8032_zero_dummy_signature() {
    use editorial_core::signature::Signer;

    let seed: [u8; 32] = [0x42u8; 32];
    let kp = Signer::keypair_from_seed(&seed);
    let msg = b"GEN.1.1 En el principio creo Dios los cielos y la tierra.";

    let sig1 = Signer::sign_deterministic_seed(&seed, msg);
    let sig2 = Signer::sign_deterministic_seed(&seed, msg);

    // 1. No-trivialidad: jamás puede ser [0u8; 64]
    assert_ne!(sig1, [0u8; 64], "La firma Ed25519 jamás puede ser un arreglo de ceros");
    // 2. Determinismo RFC 8032: misma semilla + mismo mensaje -> idéntica firma bit a bit
    assert_eq!(sig1, sig2, "RFC 8032 debe ser 100% determinista");
    // 3. Verificación positiva con la clave pública derivada
    assert!(Signer::verify_signature(kp.pk.as_ref(), msg, &sig1));
    // 4. Sensibilidad metamórfica a mutación de 1 bit
    let mut mutated_msg = msg.to_vec();
    mutated_msg[0] ^= 0x01;
    assert!(!Signer::verify_signature(kp.pk.as_ref(), &mutated_msg, &sig1));

    // 5. Separación estricta de dominio (D1-V2LF): overlay, dist-sig y eco1 jamás validan cruzado
    let sig_ov = Signer::sign_domain_separated(&kp, "EKOVOZ-OVERLAY-V3:es", msg)
        .expect("sign_domain_separated overlay");
    let sig_ov_repeat = Signer::sign_domain_separated(&kp, "EKOVOZ-OVERLAY-V3:es", msg)
        .expect("deterministic repeat");
    assert_eq!(sig_ov, sig_ov_repeat);
    assert_ne!(sig_ov, [0u8; 64]);
    assert!(Signer::verify_domain_separated(
        kp.pk.as_ref(),
        "EKOVOZ-OVERLAY-V3:es",
        msg,
        &sig_ov
    ));
    assert!(!Signer::verify_domain_separated(
        kp.pk.as_ref(),
        "EKOVOZ-DIST-SIG-V3:biblia:es:v1",
        msg,
        &sig_ov
    ));
    assert!(!Signer::verify_domain_separated(
        kp.pk.as_ref(),
        "EKOVOZ-ECO1-V3:biblia",
        msg,
        &sig_ov
    ));
    assert!(!Signer::verify_domain_separated(
        kp.pk.as_ref(),
        "EKOVOZ-OVERLAY-V3:es",
        &mutated_msg,
        &sig_ov
    ));
}

/// @ekovoz-spec[REQ-BIB-005 | Decisión 20C | biblias.md:L232-L262]
#[test]
fn test_merkle_root_sensitivity_across_66_books() {
    use editorial_core::signature::Signer;

    let books_v1: Vec<(&str, &[u8])> = vec![
        ("01_GEN|CC0-1.0", b"Bereshit bara Elohim"),
        ("40_MAT|CC-BY-SA-4.0", b"Biblos geneseos Iesou Christou"),
        ("66_REV|CC0-1.0", b"Apokalypsis Iesou Christou"),
    ];
    let books_v2: Vec<(&str, &[u8])> = vec![
        ("01_GEN|CC0-1.0", b"Bereshit bara Elohim"),
        ("40_MAT|CC-BY-SA-4.0", b"Biblos geneseos Iesou Christou!"), // 1 carácter cambiado
        ("66_REV|CC0-1.0", b"Apokalypsis Iesou Christou"),
    ];

    let root1 = Signer::compute_edition_merkle_root(&books_v1);
    let root1_repeat = Signer::compute_edition_merkle_root(&books_v1);
    let root2 = Signer::compute_edition_merkle_root(&books_v2);

    assert_eq!(root1, root1_repeat);
    assert_ne!(root1, root2, "Alterar 1 byte en cualquier libro o licencia debe cambiar el Merkle root");
}
