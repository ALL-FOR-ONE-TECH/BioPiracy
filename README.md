# BioPiracy - Secure DNA Sequence Storage & Transport

**DNASSF v1** (Rust) - Enterprise-grade secure DNA sequence encryption with automatic encoding detection and device-bound key management.

## 🚀 Quick Start

### Simple Encryption (Auto-Everything)

```bash
# Encrypt any DNA file - auto-detects encoding and format
dnassf-cli encrypt-auto -i myfile.fasta --compress

# With secure key wrapping for sharing
dnassf-cli encrypt-auto -i myfile.fasta --compress \
  --recipient-age-pub "age1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq"
```

**Features:**
- ✅ Auto-detects file encoding (UTF-8, UTF-16 LE/BE, ASCII)
- ✅ Auto-detects format (FASTA, FASTQ, GenBank)
- ✅ **RNA Support**: Automatic U→T conversion for storage
- ✅ Preserves original filenames
- ✅ Dual storage (local + databank)
- ✅ Optional Age-based key wrapping for secure sharing

## 🔐 Security Features

### Phase 1: Auto-Encoding & Smart Naming
- **Automatic encoding detection**: UTF-8, UTF-16 (with/without BOM), ASCII
- **Smart file handling**: Preserves original filenames in database
- **Dual storage**: Files stored in both input location and databank
- **Format detection**: FASTA, FASTQ, GenBank auto-recognition

### Phase 2: Device-Bound Encryption
- **Age encryption**: Industry-standard key wrapping
- **Safe key sharing**: Wrapped keys safe to transmit over network
- **Device-bound**: Each device gets unique wrapped key
- **No plain-text keys**: Keys never exposed in transit

## 📁 Project Structure

```
BioPiracy/
├── core/dnassf/           # Core encryption library
│   ├── src/
│   │   ├── lib.rs         # Public API
│   │   ├── aead.rs        # AES-256-GCM encryption
│   │   ├── format.rs      # DNASSF file format
│   │   ├── dna.rs         # DNA 2-bit encoding
│   │   ├── compress.rs    # LZ4 compression
│   │   └── workspace/     # Workspace+ (encrypted databases)
│   └── Cargo.toml
│
├── apps/dnassf-cli/       # Command-line interface
│   ├── src/
│   │   ├── main.rs        # CLI commands
│   │   └── key_wrap.rs    # Age key wrapping
│   └── Cargo.toml
│
├── services/dnassf-unwrapper/  # Remote unwrapper service
│   └── src/main.rs
│
└── databank/              # Encrypted file storage
    ├── *.dnassf           # Encrypted DNA files
    ├── *.key.age          # Wrapped keys (safe to share)
    └── dnassf.db          # Metadata database
```

## 🛠️ Installation

```bash
# Clone repository
git clone <repository-url>
cd BioPiracy

# Build release version
cargo build --release

# Binary location
./target/release/dnassf-cli
```

## 📖 Usage Examples

### Basic Encryption

```bash
# Encrypt a FASTA file (auto-generates keypair)
dnassf-cli encrypt-auto -i sample.fasta --compress

# Output:
# - sample.dnassf (encrypted file)
# - databank/sample.dnassf (backup)
# - databank/sample.fasta (original reference)
# - Secret key printed (save it!)
```

### Secure Key Wrapping

```bash
# 1. Generate Age keypair (one-time setup)
age-keygen -o my_key.txt
# Outputs: age1qqq... (public key)

# 2. Encrypt with key wrapping
dnassf-cli encrypt-auto -i sample.fasta --compress \
  --recipient-age-pub "age1qqq..."

# Output:
# - sample.dnassf (encrypted DNA)
# - sample.key.age (wrapped key - SAFE TO SHARE)
# - Both in local dir + databank
```

### Sharing Encrypted Files

```bash
# Send to recipient:
# 1. sample.dnassf (encrypted DNA data)
# 2. sample.key.age (wrapped key)

# Recipient unwraps key with their Age private key
# Then decrypts the file
```

### Workspace Management

```bash
# Create encrypted workspace
dnassf-cli workspace create -o project.workspace --name "My Project"

# Add sequences
dnassf-cli workspace add-seq -w project.workspace \
  -i sample1.fasta --label "Sample 1" --x25519-secret <key>

# List sequences
dnassf-cli workspace list -w project.workspace --x25519-secret <key>

# Extract sequence
dnassf-cli workspace extract-seq -w project.workspace \
  --id <seq_id> -o output.fasta --format fasta --x25519-secret <key>
```

## 🔑 Key Management

### Auto-Generated Keys
- DNASSF automatically generates X25519 keypairs
- Secret key printed to console (save it!)
- Public key embedded in encrypted file

### Age Key Wrapping (Recommended)
```bash
# Generate Age keypair
age-keygen -o my_key.txt

# Encrypt with wrapping
dnassf-cli encrypt-auto -i file.fasta \
  --recipient-age-pub "age1..."

# Result: .key.age file safe to share
```

### Security Best Practices
- ✅ Use `--recipient-age-pub` for sharing
- ✅ Store Age private keys securely
- ✅ Never share raw DNASSF secret keys
- ✅ Use `.key.age` files for key distribution
  
- ✅ Delete raw keys after wrapping

## 📊 File Formats

### Supported Input Formats
- **FASTA**: `>header\nACGT...` (DNA) or `>header\nAUGC...` (RNA)
- **FASTQ**: `@header\nACGT...\n+\nQQQQ...`
- **GenBank**: `LOCUS ... ORIGIN ...`
- **Raw DNA/RNA**: Plain ACGT or AUGC sequences

### RNA Support
- ✅ **Automatic Detection**: Detects U bases in sequences
- ✅ **U→T Conversion**: RNA sequences converted to DNA for storage
- ✅ **Notification**: Alerts when RNA is detected
- ✅ **Reversible**: Can be converted back to RNA if needed

**Example:**
```bash
# RNA sequence with U bases
dnassf-cli encrypt-auto -i rna_sequence.fasta --compress

# Output:
# ℹ️  Detected RNA sequence (U→T conversion for storage)
# ✓ Encrypted successfully
```

### Encoding Support
- UTF-8 (most common)
- UTF-16 LE (with/without BOM)
- UTF-16 BE (with/without BOM)
- ASCII
- Automatic detection and conversion

## 🔒 Encryption Details

### Core Encryption
- **Algorithm**: AES-256-GCM
- **Key Derivation**: HKDF-SHA256
- **Key Exchange**: X25519 (Curve25519)
- **Compression**: LZ4 (optional)
- **DNA Encoding**: 2-bit packing (optional)

### Key Wrapping
- **Algorithm**: Age (modern, audited)
- **Key Type**: X25519
- **Format**: Bech32 encoding
- **Security**: Device-bound encryption

## 🌐 Environment Variables

```bash
# TLS Configuration (for unwrapper service)
export DNASSF_TLS_CERT=/path/to/cert.pem
export DNASSF_TLS_KEY=/path/to/key.pem
export DNASSF_CLIENT_CA=/path/to/ca.pem

# Key Management
export DNASSF_X25519_KEYS=/path/to/keys/

# Audit Logging
export DNASSF_AUDIT_PATH=/path/to/audit.log
```

## 🧪 Testing

### Comprehensive Test Report

📋 **[View Full Test Report](TEST_REPORT.md)** - Detailed testing results, security audit, and bug reports.

**Quick Summary**:
- ✅ **Build Status**: All components compile successfully
- ✅ **Test Suite**: 11/11 tests passing
- ✅ **Core Functionality**: Encryption/decryption working perfectly
- ⚠️ **Known Issues**: Workspace `add-seq` command needs fix (see report)
- ⭐ **Security Rating**: Strong (AES-256-GCM, X25519, HKDF-SHA256)
- 📊 **Overall Grade**: 4/5 stars - Production-ready for basic workflows

### Running Tests

```bash
# Run all tests
cargo test --all

# Test specific package
cargo test -p dnassf
cargo test -p dnassf-cli

# Run with output
cargo test -- --nocapture
```

### Test Coverage

| Component | Tests | Status |
|-----------|-------|--------|
| Core encryption | 2 | ✅ Passing |
| Workspace operations | 6 | ✅ Passing |
| CLI functionality | 3 | ✅ Passing |
| SSH transfer | 1 | 🔶 Ignored (requires SSH server) |

**Tested Features**:
- ✅ FASTA, FASTQ, GenBank encryption
- ✅ Compression and 2-bit encoding
- ✅ Databank management
- ✅ Error handling and integrity checks
- 🔶 Age key wrapping (not tested - Age not installed)
- 🔶 SSH sharing (not tested - requires infrastructure)

## 📝 Command Reference

### Main Commands

| Command | Description |
|---------|-------------|
| `encrypt-auto` | Auto-encrypt with encoding detection |
| `decrypt` | Decrypt DNASSF file |
| `inspect` | View file header (no decryption) |
| `workspace` | Manage encrypted workspaces |

### Workspace Commands

| Command | Description |
|---------|-------------|
| `workspace create` | Create new workspace |
| `workspace add-seq` | Add sequence to workspace |
| `workspace list` | List all sequences |
| `workspace extract-seq` | Extract sequence |
| `workspace info` | Show workspace details |

## 🎯 Use Cases

1. **Secure DNA Storage**: Encrypt sensitive genetic data
2. **Safe Sharing**: Share encrypted files with wrapped keys
3. **Multi-Device**: Access from multiple devices securely
4. **Compliance**: Meet data protection requirements
5. **Research**: Protect proprietary sequences

## 🔄 Workflow Example

```bash
# 1. Researcher A encrypts data
dnassf-cli encrypt-auto -i research.fasta --compress \
  --recipient-age-pub "age1_researcher_b_pubkey"

# 2. Share files (safe over email/cloud)
# - research.dnassf
# - research.key.age

# 3. Researcher B receives and decrypts
# (Uses their Age private key to unwrap)
# Then decrypts with unwrapped DNASSF key
```

## 🚧 Future Enhancements

- [ ] OS secure storage (Windows DPAPI, macOS Keychain, Linux Secret Service)
- [ ] Multi-device key sharing command
- [ ] Key rotation support
- [ ] Hardware key support (YubiKey)
- [ ] Web interface
- [ ] Cloud storage integration

## 📄 License

Apache-2.0

## 👥 Authors

BioPiracy Team

---

**Note**: This is a secure DNA sequence storage and transport system. Always follow your organization's data handling policies and regulations when working with genetic data.
