# DNASSF CLI Command Reference

A complete guide to using the DNASSF command-line interface for DNA sequence encryption.

## Installation

```bash
# Build from source
cd /path/to/BioPiracy
cargo build --release

# The binary will be at:
./target/release/dnassf-cli
```

## Quick Start

### Get Help
```bash
dnassf-cli --help
dnassf-cli <command> --help
```

---

## 🔐 Encryption Commands

### 1. One-Step Encryption (Easiest)
The `one` command handles everything - key generation, encryption, and databank storage.

```bash
# Encrypt a FASTA file (auto-generates demo keys)
dnassf-cli one --input mysequence.fasta --file-id my_dna_project

# Encrypt raw DNA sequence text
dnassf-cli one --input "ATGCGATCGATCGATCG" --file-id quick_test

# Encrypt with custom recipient public key
dnassf-cli one \
  --input data.fasta \
  --file-id secure_data \
  --recipient-x25519-pub 0d21f2b4e3bfbd8867b9646fc0ec12403784f57048fd31aaae904bb796ba2b5a

# Add notes to your encrypted file
dnassf-cli one \
  --input sample.fasta \
  --file-id lab_sample_001 \
  --notes "Collected 2024-01-15 from Lab A"
```

### 2. Standard Encrypt
Full control over encryption with all options.

```bash
dnassf-cli encrypt \
  --input sequence.fasta \
  --output encrypted.dnassf \
  --recipient-x25519-pub YOUR_PUBLIC_KEY_HEX \
  --compress \
  --dna2bit \
  --file-id "project_alpha" \
  --uploader "researcher_name" \
  --notes "Experiment batch 42"
```

### 3. Auto-Encrypt (Smart Detection)
Automatically detects encoding (UTF-8, UTF-16, ASCII) and encrypts.

```bash
dnassf-cli encrypt-auto \
  --input any_file.fasta \
  --compress \
  --dna2bit \
  --file-id smart_encrypted
```

---

## 🔓 Decryption Commands

### Decrypt File
```bash
# Basic decryption
dnassf-cli decrypt \
  --input encrypted.dnassf \
  --output decrypted.fasta \
  --x25519-secret YOUR_SECRET_KEY_HEX

# Decryption via mTLS unwrap server (advanced)
dnassf-cli decrypt \
  --input encrypted.dnassf \
  --output decrypted.fasta \
  --unwrap-url https://unwrap.example.com \
  --mtls-cert client.crt \
  --mtls-key client.key \
  --ca-cert ca.crt
```

---

## 📁 Format Conversion

### FASTA to DNASSF
```bash
# Convert and encrypt FASTA file
dnassf-cli fasta2-dnassf \
  --input sequence.fasta \
  --output encrypted.dnassf

# With recipient key
dnassf-cli fasta2-dnassf \
  --input sequence.fasta \
  --output encrypted.dnassf \
  --recipient-x25519-pub PUBLIC_KEY_HEX
```

### DNASSF to FASTA
```bash
dnassf-cli dnassf2-fasta \
  --input encrypted.dnassf \
  --output decrypted.fasta \
  --x25519-secret SECRET_KEY_HEX
```

### FASTQ Conversion
```bash
# Encrypt FASTQ
dnassf-cli fastq2-dnassf --input reads.fastq --output reads.dnassf

# Decrypt to FASTQ
dnassf-cli dnassf2-fastq --input reads.dnassf --output reads.fastq --x25519-secret KEY
```

### GenBank Conversion
```bash
dnassf-cli genbank2-dnassf --input sequence.gb --output sequence.dnassf
```

---

## 📚 Databank Commands

### List All Files
```bash
dnassf-cli list-databank
```

### Inspect File Metadata
```bash
dnassf-cli inspect --input databank/myfile.dnassf
```

**Output includes:**
- Magic number and flags
- File ID and creation timestamp
- Key fingerprint
- DNA encoding type
- Base count and hash

---

## 📦 Workspace Commands

### Create New Workspace
```bash
dnassf-cli workspace create \
  --name "My Lab Project" \
  --path ./my_workspace \
  --owner "Dr. Smith"
```

### Add Sequence to Workspace
```bash
dnassf-cli workspace add-seq \
  --workspace ./my_workspace \
  --input sequence.fasta \
  --label "Sample A1"
```

### List Sequences in Workspace
```bash
dnassf-cli workspace list --workspace ./my_workspace
```

### Show Workspace Info
```bash
dnassf-cli workspace info --workspace ./my_workspace
```

### Add Attachment
```bash
dnassf-cli workspace attach \
  --workspace ./my_workspace \
  --file notes.pdf \
  --label "Experiment Notes"
```

### Export Database
```bash
dnassf-cli workspace export-db \
  --workspace ./my_workspace \
  --output exported.db
```

### Extract Sequence
```bash
dnassf-cli workspace extract-seq \
  --workspace ./my_workspace \
  --label "Sample A1" \
  --output extracted.fasta
```

---

## ✅ Verification

### Verify File Integrity
```bash
dnassf-cli verify \
  --input encrypted.dnassf \
  --x25519-secret YOUR_SECRET_KEY_HEX
```

---

## 🌐 Network Commands

### Share via SSH/SCP
```bash
dnassf-cli share \
  --input encrypted.dnassf \
  --host user@remote.server.com \
  --remote-path /data/shared/
```

### SSH Tunnel
```bash
dnassf-cli ssh-tunnel \
  --host user@server.com \
  --local-port 8080 \
  --remote-port 443
```

### Secure Server Mode
```bash
dnassf-cli serve \
  --cert server.crt \
  --key server.key \
  --ca-cert ca.crt \
  --port 8443
```

---

## 💡 Common Workflows

### Workflow 1: Quick Encryption Demo
```bash
# Step 1: Encrypt a file
dnassf-cli one --input mydata.fasta --file-id demo

# Step 2: View in databank
dnassf-cli list-databank

# Step 3: Inspect the encrypted file
dnassf-cli inspect -i databank/xxxx-demo.dnassf
```

### Workflow 2: Secure Sharing
```bash
# Sender: Encrypt with recipient's public key
dnassf-cli encrypt \
  -i sensitive.fasta \
  -o sensitive.dnassf \
  --recipient-x25519-pub RECIPIENT_PUBLIC_KEY

# Recipient: Decrypt with their secret key
dnassf-cli decrypt \
  -i sensitive.dnassf \
  -o sensitive.fasta \
  --x25519-secret MY_SECRET_KEY
```

### Workflow 3: Lab Workspace
```bash
# Create workspace
dnassf-cli workspace create --name "Experiment 2024" --path ./exp2024

# Add multiple sequences
dnassf-cli workspace add-seq --workspace ./exp2024 -i sample1.fasta --label "Control"
dnassf-cli workspace add-seq --workspace ./exp2024 -i sample2.fasta --label "Treatment A"
dnassf-cli workspace add-seq --workspace ./exp2024 -i sample3.fasta --label "Treatment B"

# List all
dnassf-cli workspace list --workspace ./exp2024
```

---

## 🔑 Key Management

Keys are X25519 (Curve25519) format:
- **Public Key**: 64 hex characters (32 bytes) - safe to share
- **Secret Key**: 64 hex characters (32 bytes) - keep private!

Example keys generated by `one` command:
```
pub=0d21f2b4e3bfbd8867b9646fc0ec12403784f57048fd31aaae904bb796ba2b5a
sec=650eeb2b34dce0dc2c228d77dc4bf91250e34f9caa8f75c026965eba9e4aaf8e
```

---

## 📋 Command Reference

| Command | Description |
|---------|-------------|
| `one` | Single-step encryption with auto key generation |
| `encrypt` | Encrypt with specified key |
| `decrypt` | Decrypt with secret key |
| `encrypt-auto` | Auto-detect encoding and encrypt |
| `fasta2-dnassf` | Convert FASTA to encrypted format |
| `dnassf2-fasta` | Decrypt to FASTA format |
| `fastq2-dnassf` | Convert FASTQ to encrypted format |
| `dnassf2-fastq` | Decrypt to FASTQ format |
| `genbank2-dnassf` | Convert GenBank to encrypted format |
| `inspect` | View file metadata |
| `verify` | Verify file integrity |
| `list-databank` | List all encrypted files |
| `workspace` | Workspace management |
| `share` | Share via SSH/SCP |
| `serve` | Start mTLS unwrap server |

---

## 🛡️ Security Features

- **AES-256-GCM** encryption
- **X25519** key exchange (Curve25519)
- **HKDF-SHA256** key derivation
- **BLAKE3** integrity hashing
- **2-bit DNA encoding** for compression
- **Zlib compression** support
- **mTLS** for secure key unwrapping

---

*BioPiracy Project - DNASSF CLI v0.1.0*
