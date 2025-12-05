# BioPiracy - Complete Developer Guide

## 🚀 Quick Start (5 Minutes)

### 1. Build the Project

```powershell
# Navigate to project
cd X:\BioPiracy

# Build release version (optimized)
cargo build --bin dnassf-cli --release

# Binary location
cd target\release
```

### 2. Your First Encryption

```powershell
# Create a test DNA file
echo ">test_sequence`nACGTACGTTAGCTAGCTAGCTAGC" > test.fasta

# Encrypt it
.\dnassf-cli encrypt-auto -i test.fasta --compress

# Output shows:
# - Encrypted file: test.dnassf
# - Secret key: 79f72a3a... (SAVE THIS!)
```

### 3. List Your Files

```powershell
.\dnassf-cli list-databank
```

---

## 📖 Complete Usage Guide

### Available Commands

```powershell
.\dnassf-cli --help
```

**Main Commands:**
- `encrypt-auto` - Auto-encrypt with encoding detection
- `decrypt` - Decrypt DNASSF file
- `list-databank` - List encrypted files
- `share` - Share file via SSH (NEW!)
- `workspace` - Manage encrypted workspaces

---

## 🔐 Encryption Workflow

### Basic Encryption

```powershell
# Encrypt any DNA file (auto-detects format)
.\dnassf-cli encrypt-auto -i myfile.fasta --compress

# With 2-bit DNA encoding (saves space)
.\dnassf-cli encrypt-auto -i myfile.fasta --compress --dna2bit

# Custom file ID
.\dnassf-cli encrypt-auto -i myfile.fasta --compress --file-id "sample_001"
```

**Supported Formats:**
- FASTA (`>header\nACGT...`)
- FASTQ (`@header\nACGT...\n+\nQQQQ...`)
- GenBank (`LOCUS ... ORIGIN ...`)
- Raw DNA/RNA sequences

**Supported Encodings:**
- UTF-8
- UTF-16 LE/BE (with/without BOM)
- ASCII
- Auto-detection!

### RNA Support

```powershell
# RNA sequences automatically converted (U→T)
echo ">rna_seq`nAUGCUAGCUAGC" > rna.fasta
.\dnassf-cli encrypt-auto -i rna.fasta --compress

# Output:
# ℹ️  Detected RNA sequence (U→T conversion for storage)
```

---

## 🔑 Key Management

### Understanding Keys

**Each encrypted file has TWO keys:**

1. **DNASSF Secret Key** (X25519)
   - 32 bytes (64 hex characters)
   - Generated randomly for EACH file
   - **UNIQUE per file** - NOT static!
   - Example: `79f72a3a74f5d475d00516722a77cb2da3526f8c53d1b623361bc6bae80e7331`

2. **Age Public Key** (for wrapping)
   - Used to wrap the DNASSF key
   - Device-specific
   - Example: `age1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq`

### Key Security Levels

#### Level 1: Basic (Demo Mode)
```powershell
# Encrypt without key wrapping
.\dnassf-cli encrypt-auto -i file.fasta --compress

# ⚠️ Secret key printed to console
# ⚠️ You must save it manually
# ⚠️ Share key via secure channel (encrypted email, Signal, etc.)
```

#### Level 2: Secure (Age Wrapping)
```powershell
# 1. Recipient generates Age keypair
age-keygen -o recipient_key.txt
# Outputs: age1qqq... (public key)

# 2. Encrypt with key wrapping
.\dnassf-cli encrypt-auto -i file.fasta --compress \
  --recipient-age-pub "age1qqq..."

# ✅ Creates .key.age file (safe to share!)
# ✅ No raw key exposure
```

#### Level 3: Enterprise (SSH Transfer)
```powershell
# Share via SSH with automatic key wrapping
.\dnassf-cli share --file file.dnassf \
  --recipient user@remote-host \
  --recipient-age-pub "age1qqq..." \
  --ssh-key ~/.ssh/id_ed25519

# ✅ Encrypted transfer
# ✅ Integrity verification (SHA256)
# ✅ Atomic operations
```

---

## 📤 Sharing Files

### Method 1: Manual Sharing (Basic)

**Sender:**
```powershell
# 1. Encrypt file
.\dnassf-cli encrypt-auto -i data.fasta --compress

# 2. Save the secret key shown
# Secret: 79f72a3a...

# 3. Send files via email/cloud:
#    - data.dnassf (encrypted file)
#    - Secret key (via secure channel)
```

**Recipient:**
```powershell
# Decrypt with secret key
.\dnassf-cli decrypt -i data.dnassf -o decrypted.fasta \
  --x25519-secret 79f72a3a74f5d475d00516722a77cb2da3526f8c53d1b623361bc6bae80e7331
```

### Method 2: Age Key Wrapping (Secure)

**Recipient Setup (One-Time):**
```powershell
# Install Age
cargo install age

# Generate keypair
age-keygen -o my_key.txt

# Share public key with sender
# Public key: age1qqq...
```

**Sender:**
```powershell
# Encrypt with recipient's Age public key
.\dnassf-cli encrypt-auto -i data.fasta --compress \
  --recipient-age-pub "age1qqq..."

# Files created:
# - data.dnassf (encrypted data)
# - data.key.age (wrapped key - SAFE TO SHARE!)

# Send both files via email/cloud
```

**Recipient:**
```powershell
# 1. Unwrap key
age --decrypt -i my_key.txt data.key.age > unwrapped_key.txt

# 2. Decrypt file
.\dnassf-cli decrypt -i data.dnassf -o decrypted.fasta \
  --x25519-secret $(cat unwrapped_key.txt)

# 3. Cleanup
rm unwrapped_key.txt
```

### Method 3: SSH Transfer (Enterprise)

**Recipient Setup (One-Time):**
```powershell
# 1. Create SSH user
sudo useradd -m dnassf_receiver

# 2. Create directories
sudo mkdir -p /home/dnassf_receiver/dnassf_received/incoming/{.part,ready}
sudo chown -R dnassf_receiver:dnassf_receiver /home/dnassf_receiver

# 3. Add sender's SSH public key
sudo -u dnassf_receiver mkdir -p /home/dnassf_receiver/.ssh
# Add sender's public key to authorized_keys

# 4. Generate Age keypair
age-keygen -o /home/dnassf_receiver/.age/key.txt
# Share public key with sender
```

**Sender:**
```powershell
# 1. Generate SSH key (if needed)
ssh-keygen -t ed25519 -f ~/.ssh/dnassf_key

# 2. Copy public key to recipient
ssh-copy-id -i ~/.ssh/dnassf_key.pub dnassf_receiver@remote-host

# 3. Share file
.\dnassf-cli share --file data.dnassf \
  --recipient dnassf_receiver@remote-host \
  --recipient-age-pub "age1qqq..." \
  --ssh-key ~/.ssh/dnassf_key

# ✅ Automatic transfer
# ✅ SHA256 verification
# ✅ Atomic operations
```

**Recipient:**
```powershell
# Files arrive in ~/dnassf_received/incoming/ready/<uuid>/

# 1. Unwrap key
age --decrypt -i ~/.age/key.txt file.key.age > unwrapped_key.txt

# 2. Decrypt
.\dnassf-cli decrypt -i file.dnassf -o decrypted.fasta \
  --x25519-secret $(cat unwrapped_key.txt)
```

---

## 🔒 Security Model

### Key Generation

**IMPORTANT:** Keys are **NOT static** - each file gets a unique key!

```
File 1: test.fasta
  └─ Secret: 79f72a3a... (unique)

File 2: sample.fasta
  └─ Secret: a3b5c7d9... (different!)

File 3: data.fasta
  └─ Secret: 1f2e3d4c... (different!)
```

**Why?**
- ✅ Compromise of one key doesn't affect other files
- ✅ Each file is independently secure
- ✅ Better key rotation
- ✅ Follows cryptographic best practices

### Key Storage

**Never store raw keys in:**
- ❌ Plain text files
- ❌ Git repositories
- ❌ Email
- ❌ Cloud storage (unencrypted)

**Safe storage:**
- ✅ Password managers (1Password, Bitwarden)
- ✅ Age-wrapped .key.age files
- ✅ OS secure storage (future: Windows DPAPI, macOS Keychain)
- ✅ Hardware keys (future: YubiKey)

---

## 📊 Database & Databank

### Structure

```
X:\BioPiracy\
├── target\release\
│   └── dnassf-cli.exe
│
└── databank\
    ├── dnassf.db           # SQLite database
    ├── test.dnassf         # Encrypted files
    ├── test.fasta          # Original files (reference)
    └── test.key.age        # Wrapped keys (if used)
```

### List Files

```powershell
# List all files
.\dnassf-cli list-databank

# Filter by name
.\dnassf-cli list-databank --filter "test"

# Detailed view
.\dnassf-cli list-databank --detailed
```

---

## 🛠️ Development Workflow

### Building

```powershell
# Debug build (fast, unoptimized)
cargo build --bin dnassf-cli

# Release build (slow, optimized)
cargo build --bin dnassf-cli --release

# Run without building
cargo run --bin dnassf-cli -- encrypt-auto -i test.fasta --compress
```

### Testing

```powershell
# Run all tests
cargo test --all

# Test specific package
cargo test -p dnassf

# Run with output
cargo test -- --nocapture
```

### Adding New Features

1. Edit source: `apps/dnassf-cli/src/main.rs`
2. Rebuild: `cargo build --bin dnassf-cli --release`
3. Test: `.\target\release\dnassf-cli <command>`

---

## 🌐 Multi-System Deployment

### System A (Sender)

```powershell
# 1. Build
cargo build --bin dnassf-cli --release

# 2. Encrypt files
.\target\release\dnassf-cli encrypt-auto -i data.fasta --compress \
  --recipient-age-pub "age1_system_b_pubkey"

# 3. Share
# Option A: SSH
.\target\release\dnassf-cli share --file data.dnassf \
  --recipient user@system-b \
  --recipient-age-pub "age1_system_b_pubkey"

# Option B: Manual (copy files)
# - data.dnassf
# - data.key.age
```

### System B (Recipient)

```powershell
# 1. Build (same version!)
cargo build --bin dnassf-cli --release

# 2. Generate Age key (one-time)
age-keygen -o my_key.txt
# Share public key with System A

# 3. Receive files (if manual)
# Copy data.dnassf and data.key.age

# 4. Unwrap key
age --decrypt -i my_key.txt data.key.age > unwrapped_key.txt

# 5. Decrypt
.\target\release\dnassf-cli decrypt -i data.dnassf -o decrypted.fasta \
  --x25519-secret $(cat unwrapped_key.txt)
```

---

## 📝 Developer Notes

### Key Points

1. **Keys are per-file, not per-system**
   - Each encrypted file has its own unique DNASSF secret
   - Age keys are per-device for wrapping

2. **Build before testing**
   - Always rebuild after code changes
   - Use `--release` for production

3. **Databank location**
   - Created in current directory
   - Use `cd` to change location

4. **SSH requirements**
   - OpenSSH or compatible
   - Ed25519 keys recommended
   - Public-key auth only

### Common Issues

**"Command not found"**
```powershell
# Use .\ prefix in PowerShell
.\dnassf-cli list-databank
```

**"Unrecognized subcommand"**
```powershell
# Rebuild after adding new commands
cargo build --bin dnassf-cli --release
```

**"SSH authentication failed"**
```powershell
# Check SSH key permissions
icacls ~/.ssh/id_ed25519  # Should be restricted

# Test SSH connection
ssh -i ~/.ssh/dnassf_key user@host
```

---

## 🎯 Use Cases

### Research Lab

```powershell
# Researcher A encrypts data
.\dnassf-cli encrypt-auto -i experiment_001.fasta --compress \
  --recipient-age-pub "age1_researcher_b"

# Share via SSH
.\dnassf-cli share --file experiment_001.dnassf \
  --recipient researcher_b@lab-server \
  --recipient-age-pub "age1_researcher_b"
```

### Biotech Company

```powershell
# Encrypt proprietary sequences
.\dnassf-cli encrypt-auto -i proprietary_seq.fasta --compress \
  --file-id "PROP-2025-001"

# Store in secure databank
# Keys managed via enterprise key management
```

### Multi-Site Collaboration

```powershell
# Site A encrypts
.\dnassf-cli encrypt-auto -i shared_data.fasta --compress \
  --recipient-age-pub "age1_site_b" \
  --recipient-age-pub "age1_site_c"  # Future: multi-recipient

# Each site unwraps with their own Age key
```

---

## 🔮 Roadmap

### Implemented ✅
- Auto-encoding detection
- RNA support (U→T)
- Age key wrapping
- SSH file sharing
- SHA256 verification
- Databank management

### Coming Soon ⏳
- OS secure storage (DPAPI, Keychain)
- Multi-recipient encryption
- Auto-receive service
- Web dashboard
- Hardware key support (YubiKey)

---

## 📞 Support

For issues or questions:
1. Check this guide
2. Run `.\dnassf-cli --help`
3. Check walkthrough.md
4. Review implementation_plan.md

**Remember:** Keys are unique per file, not static!
