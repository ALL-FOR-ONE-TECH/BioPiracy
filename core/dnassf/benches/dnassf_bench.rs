use criterion::{black_box, criterion_group, criterion_main, Criterion, Throughput};
use dnassf::{create_dnassf, Flags, HeaderV1, KeyWrapMode};

fn generate_random_dna(size_mb: usize) -> Vec<u8> {
    let mut v = Vec::with_capacity(size_mb * 1024 * 1024);
    let bases = b"ACGT";
    for _ in 0..(size_mb * 1024 * 1024) {
        v.push(bases[rand::random::<usize>() % 4]);
    }
    v
}

fn bench_encryption(c: &mut Criterion) {
    let mut group = c.benchmark_group("dnassf_encryption");
    
    // Benchmark 1MB payload
    let data_1mb = generate_random_dna(1);
    let pub_key = [0u8; 32]; // dummy x25519 pub key
    let mut header = HeaderV1 {
        file_id: "bench_id".to_string(),
        created_at: "2026-04-10T00:00:00Z".to_string(),
        uploader: "bench".to_string(),
        key_fingerprint: "stub".to_string(),
        sym_algo: "AES-256-GCM".to_string(),
        kdf: "HKDF-SHA256".to_string(),
        dna_encoding: "2-bit".to_string(),
        dna_length: 0,
        constraints: dnassf::Constraints { gc_min: None, gc_max: None, max_homopolymer: None },
        policy: dnassf::Policy { unwrap_requires: None },
        notes: None,
    };

    group.throughput(Throughput::Bytes(data_1mb.len() as u64));
    group.bench_function("encrypt_1mb", |b| {
        b.iter(|| {
            let res = create_dnassf(
                black_box(&data_1mb),
                black_box(&pub_key),
                KeyWrapMode::X25519Seal,
                Flags::from_byte(0b0000_0001), // assume 2-bit
                header.clone()
            );
            black_box(res);
        })
    });

    group.finish();
}

criterion_group!(benches, bench_encryption);
criterion_main!(benches);
