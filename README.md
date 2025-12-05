# DNASSF v1 (Rust)

**Secure DNA Sequence Storage & Transport System - Single Unified Application**

✓ **All-in-One Binary**: CLI + Database + Unwrapper Service integrated
✓ **Maximum Security**: AES-256-GCM, X25519/RSA-OAEP, mTLS, SSH tunnels
✓ **Auto-Detection**: FASTA, FASTQ, GenBank, raw DNA text
✓ **SQLite Database**: Automatic creation and management
✓ **Secure Transport**: SCP + SSH tunnel support

## Quick Start (Single Command)

```bash
# Navigate to project directory
cd x:\BioPiracy

# Run directly (no build needed for development)
cargo run -- one -i "ACGTACGTTAGCTAGC"

# Or build once and use the binary
cargo build --release
.\target\release\dnassf-cli one -i "ACGTACGTTAGCTAGC"
```

## Encrypt

```bash
# recipient_x25519_pub is 32-byte hex public key
./target/release/dnassf-cli encrypt -i input.bin -o out.dnassf --recipient-x25519-pub <64-hex>
```

### 2. List Your Databank

```bash
# List all files
cargo run -- list

# Filter by name
cargo run -- list --filter "sample"

# Limit results
cargo run -- list --limit 50
```

## Decrypt via unwrap service (mTLS over SSH)

1) Start service on remote host:
```bash
DNASSF_TLS_CERT=server.pem DNASSF_TLS_KEY=server.key DNASSF_CLIENT_CA=client-ca.pem DNASSF_X25519_KEYS=keys \
  ./target/release/dnassf-unwrapper
```

2) SSH port-forward from client:
```bash
ssh -L 8443:127.0.0.1:18443 user@host
```

3) Decrypt using service:
```bash
./target/release/dnassf-cli decrypt -i out.dnassf -o output.bin \
  --unwrap-url https://localhost:8443 \
  --mtls-cert client.pem --mtls-key client.key --ca-cert client-ca.pem
```

## All Features in One Binary

This single application includes:
- **DNA Storage**: Convert any format to encrypted `.dnassf`
- **Database**: SQLite-based databank (auto-created)
- **Transport**: Secure file transfer via SSH/SCP
- **Unwrapper Service**: mTLS server for remote key operations
- **Format Support**: FASTA, FASTQ, GenBank, raw text

---

## Quick Start - Simple Workflow

### 1. Store DNA in Databank (One Command)

The `one` command accepts DNA in **any format** and stores it in the databank:

```bash
# From raw DNA text (simplest)
cargo run -- one -i "ACGTACGTTAGC"
```

## Key store (service)

- Provide X25519 private keys as hex in files under directory `DNASSF_X25519_KEYS`. Each file name must equal the `key_fingerprint` value recorded in the `.dnassf` header.

## Security notes

- Uses AES-256-GCM with 12-byte nonce and 16-byte tag; AAD binds the serialized header SHA-256.
- X25519 ECDH + HKDF-SHA256 derives KEK to wrap the symmetric AES key.
- mTLS client auth is enforced by rustls with a pinned client CA.


