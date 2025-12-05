use dnassf::{create_dnassf, open_dnassf, format::{HeaderV1, Constraints, Policy, KeyWrapMode}, format::Flags, KeySource};
use time::OffsetDateTime;

#[test]
fn roundtrip_x25519_raw() {
    let mut flags = Flags::from_byte(0);
    let now = OffsetDateTime::now_utc().format(&time::format_description::well_known::Rfc3339).unwrap();
    let header = HeaderV1 {
        file_id: "t.bin".into(),
        created_at: now,
        uploader: "tester".into(),
        key_fingerprint: "x25519 SHA256:test".into(),
        sym_algo: "AES-256-GCM".into(),
        kdf: "HKDF-SHA256".into(),
        dna_encoding: "raw".into(),
        dna_length: 0,
        constraints: Constraints { gc_min: None, gc_max: None, max_homopolymer: None },
        policy: Policy { unwrap_requires: None },
        notes: None,
    };
    let sk = x25519_dalek::StaticSecret::random_from_rng(rand::rngs::OsRng);
    let pk = x25519_dalek::PublicKey::from(&sk);
    let data = b"hello world".to_vec();

    let file = create_dnassf(&data, pk.as_bytes(), KeyWrapMode::X25519Seal, flags, header).unwrap();
    let out = open_dnassf(&file, KeySource::X25519Secret(sk.as_bytes())).unwrap();
    assert_eq!(out, data);
}

#[test]
fn tamper_header_fails() {
    let mut flags = Flags::from_byte(0);
    let now = OffsetDateTime::now_utc().format(&time::format_description::well_known::Rfc3339).unwrap();
    let header = HeaderV1 {
        file_id: "t.bin".into(),
        created_at: now,
        uploader: "tester".into(),
        key_fingerprint: "x25519 SHA256:test".into(),
        sym_algo: "AES-256-GCM".into(),
        kdf: "HKDF-SHA256".into(),
        dna_encoding: "raw".into(),
        dna_length: 0,
        constraints: Constraints { gc_min: None, gc_max: None, max_homopolymer: None },
        policy: Policy { unwrap_requires: None },
        notes: None,
    };
    let sk = x25519_dalek::StaticSecret::random_from_rng(rand::rngs::OsRng);
    let pk = x25519_dalek::PublicKey::from(&sk);
    let data = b"hello world".to_vec();
    let mut file = create_dnassf(&data, pk.as_bytes(), KeyWrapMode::X25519Seal, flags, header).unwrap();

    // Flip a byte in header JSON length (at offset 12..16), causing AAD mismatch or parse failure
    file[12] ^= 0x01;
    let res = open_dnassf(&file, KeySource::X25519Secret(sk.as_bytes()));
    assert!(res.is_err());
}


