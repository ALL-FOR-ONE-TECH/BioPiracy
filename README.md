# BioPiracy — DNASSF: Secure DNA Sequence Storage & Transport

Enterprise-grade tooling for encrypting, storing, and sharing DNA/RNA sequence files with device-bound key management and modern key-wrapping (Age / X25519). Built in Rust as a workspace (core library + CLI + services).

One-line summary: DNASSF packages DNA/RNA files into a compact encrypted format with automatic format/encoding detection, optional compression and 2-bit DNA packing, and safe, shareable wrapped keys.

Why this project exists
- Genetics data is sensitive: accidental disclosure has serious consequences for privacy and IP. DNASSF makes it practical to encrypt sequences at rest and in transit with modern, auditable cryptography.

Highlights
- Auto-detection: file encoding (UTF-8/16/ASCII) and sequence format (FASTA/FASTQ/GenBank).
- RNA-aware: detects U bases and converts to DNA for storage (reversible on export).
- Strong crypto: AES-256-GCM + HKDF-SHA256, X25519 key exchange, Age-compatible key wrapping.
- Compact storage: optional LZ4 compression and 2-bit DNA packing.
- Dual storage model: keeps a copy in the original location and an encrypted copy in the local databank with metadata.
- Workspace support: encrypted workspaces for multiple sequences.

Quick start — build and run
```bash
# Clone and build (stable Rust >= 1.75 recommended)
git clone https://github.com/ALL-FOR-ONE-TECH/BioPiracy.git
cd BioPiracy
cargo build --release

# CLI binary
./target/release/dnassf-cli
```

Encrypt a file (auto everything)
```bash
# Auto-detects encoding and format, compresses payload
dnassf-cli encrypt-auto -i myfile.fasta --compress

# With Age key wrapping for safe sharing
dnassf-cli encrypt-auto -i myfile.fasta --compress \
  --recipient-age-pub "age1..."
```

Common workflows
- Encrypt & store: encrypt locally and push to the databank directory (databank/).
- Share: produce a .key.age file (Age-wrapped symmetric key) and send it with the .dnassf file.
- Decrypt: recipient unwraps the .key.age using their Age private key, then uses dnassf-cli to decrypt.
- Workspaces: create encrypted workspaces and manage multiple sequences with workspace subcommands.

Project layout (top-level, important files)
```
core/dnassf/            Core Rust library: format, AEAD, packing, compression, workspace
  src/                   lib.rs + modules (aead, dna, compress, workspace, wrap)
apps/dnassf-cli/         CLI that exposes encrypt/decrypt/workspace commands
services/dnassf-unwrapper/  Optional remote unwrap service (mTLS + Age)
databank/                Local encrypted storage and metadata (dnassf.db + .dnassf files)
Cargo.toml               Workspace configuration & shared deps
README.md                This file (improved)
TEST_REPORT.md           Test coverage and security notes
PAPER_* / *.tex/.pptx    Research paper sources and slides
```

How it works (runtime shape)
- The CLI calls into the dnassf library to build a DNASSF file:
  1) (optional) 2-bit DNA packing — reduces storage for DNA-only payloads
  2) (optional) compression (LZ4/Zlib)
  3) AEAD encryption (AES-256-GCM) using a generated symmetric key
  4) Symmetric key is wrapped for recipients (X25519/Age or RSA when enabled)
  5) File contains header JSON, wrapped key, IV, ciphertext and metadata
- Unwrapping and decryption reverse the process; flags in the header drive decompression/unpacking.

Supported input formats
- FASTA, FASTQ, GenBank, or raw A/C/G/T/U sequences. RNA is detected (U bases) and converted to DNA for storage.

Environment and configuration
- TLS for remote unwrapper service:
  - DNASSF_TLS_CERT, DNASSF_TLS_KEY, DNASSF_CLIENT_CA
- Local key and audit paths:
  - DNASSF_X25519_KEYS, DNASSF_AUDIT_PATH

Testing
- Run the full test suite with:
```bash
# From repository root
cargo test --all
# Run specific package tests
cargo test -p dnassf
cargo test -p dnassf-cli
```

Security notes & best practices
- Always keep private keys offline and protected by your OS/key manager.
- Prefer Age-wrapped keys for sharing instead of exporting raw symmetric secrets.
- Do not check private keys into source control. Use environment variables or OS secret stores.
- This repository includes a SECURITY.md and a TEST_REPORT.md — read those before deployment.

Development
- The workspace is configured in Cargo.toml. Default member: apps/dnassf-cli.
- Build the CLI during development with `cargo run -p dnassf-cli -- <command>` to avoid installing the binary.

Contributing
- Feel free to open issues for feature requests or bugs.
- Follow the Developer Guide (DEVELOPER_GUIDE.md) for coding conventions and how to run the test harness.

License
- Apache-2.0

Authors
- BioPiracy Team

Important reminder
- This software is intended for handling genetic data. Follow your local laws, institutional policies, and ethical guidelines when encrypting or sharing biological sequences.
