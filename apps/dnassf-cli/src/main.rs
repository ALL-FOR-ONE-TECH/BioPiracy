use anyhow::{anyhow, Context, Result};
use clap::{Parser, Subcommand};
use dnassf::{create_dnassf, open_dnassf, HeaderV1, Flags, KeyWrapMode, KeySource, Constraints, Policy};
use dnassf::workspace::Workspace;
use dnassf::workspace::format::Serializer;
use std::fs;
use std::path::{Path, PathBuf};
use time::OffsetDateTime;
use blake3;
use sha2::{Digest, Sha512};
use rusqlite::{Connection, params};

mod key_wrap;
mod ssh_transfer;
mod manifest;
mod share_helpers;

use share_helpers::{find_file_in_databank, parse_ssh_recipient, expand_tilde};

#[derive(Parser)]
#[command(name = "dnassf", version)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Start the secure unwrapper service (mTLS server)
    Serve {
        /// TLS certificate file (PEM)
        #[arg(long)] tls_cert: PathBuf,
        /// TLS private key file (PEM)
        #[arg(long)] tls_key: PathBuf,
        /// Client CA certificate for mTLS (PEM)
        #[arg(long)] client_ca: PathBuf,
        /// Directory containing X25519 private keys
        #[arg(long)] keys_dir: PathBuf,
        /// Bind address (default: 127.0.0.1:18443)
        #[arg(long, default_value = "127.0.0.1:18443")] bind: String,
    },
    Encrypt {
        #[arg(short, long)] input: PathBuf,
        #[arg(short, long)] output: PathBuf,
        #[arg(long, value_parser = parse_hex32)] recipient_x25519_pub: String,
        #[arg(long, default_value_t = true)] compress: bool,
        #[arg(long, default_value_t = true)] dna2bit: bool,
        #[arg(long)] file_id: Option<String>,
        #[arg(long)] uploader: Option<String>,
        #[arg(long)] notes: Option<String>,
    },
    Decrypt {
        #[arg(short, long)] input: PathBuf,
        #[arg(short, long)] output: PathBuf,
        #[arg(long, value_parser = parse_hex32)] x25519_secret: Option<String>,
        #[arg(long)] unwrap_url: Option<String>,
        #[arg(long)] mtls_cert: Option<PathBuf>,
        #[arg(long)] mtls_key: Option<PathBuf>,
        #[arg(long)] ca_cert: Option<PathBuf>,
    },
    Fasta2Dnassf {
        #[arg(short, long)] input: PathBuf,
        #[arg(short, long)] output: PathBuf,
        /// Optional recipient X25519 public key hex (32 bytes). If omitted, a demo keypair is generated and printed.
        #[arg(long, value_parser = parse_hex32)] recipient_x25519_pub: Option<String>,
    },
    Fastq2Dnassf {
        #[arg(short, long)] input: PathBuf,
        #[arg(short, long)] output: PathBuf,
        #[arg(long, value_parser = parse_hex32)] recipient_x25519_pub: Option<String>,
    },
    Genbank2Dnassf {
        #[arg(short, long)] input: PathBuf,
        #[arg(short, long)] output: PathBuf,
        #[arg(long, value_parser = parse_hex32)] recipient_x25519_pub: Option<String>,
    },
    ToDnassf {
        #[arg(short, long)] input: PathBuf,
        #[arg(short, long)] output: PathBuf,
        #[arg(long, value_parser = parse_hex32)] recipient_x25519_pub: Option<String>,
    },
    Dnassf2Fasta {
        #[arg(short, long)] input: PathBuf,
        #[arg(short, long)] output: PathBuf,
        #[arg(long, value_parser = parse_hex32)] x25519_secret: String,
    },
    Dnassf2Fastq {
        #[arg(short, long)] input: PathBuf,
        #[arg(short, long)] output: PathBuf,
        #[arg(long, value_parser = parse_hex32)] x25519_secret: String,
    },
    FromDnassf {
        #[arg(short, long)] input: PathBuf,
        #[arg(short, long)] output: PathBuf,
        #[arg(long, value_parser = parse_hex32)] x25519_secret: Option<String>,
        #[arg(long)] unwrap_url: Option<String>,
        #[arg(long)] mtls_cert: Option<PathBuf>,
        #[arg(long)] mtls_key: Option<PathBuf>,
        #[arg(long)] ca_cert: Option<PathBuf>,
        /// Output format: fasta or fastq
        #[arg(long, default_value = "fasta")] format: String,
    },
    Inspect {
        #[arg(short, long)] input: PathBuf,
    },
    One {
        /// Input: file path, '-' for stdin, or raw DNA sequence text (e.g., "ACGTACGT")
        #[arg(short, long)] input: String,
        /// Databank storage directory (files will be stored here)
        #[arg(long, default_value = "databank")] store_dir: PathBuf,
        /// SQLite database path (created if missing)
        #[arg(long, default_value = "databank/dnassf.db")] db: PathBuf,
        /// Optional recipient X25519 public key hex (32 bytes). If omitted, a demo keypair is generated and printed
        #[arg(long, value_parser = parse_hex32)] recipient_x25519_pub: Option<String>,
        /// Optional custom file ID/name for the database entry
        #[arg(long)] file_id: Option<String>,
        /// Optional notes/description
        #[arg(long)] notes: Option<String>,
    },
    Send {
        /// DB row id or a direct path to .dnassf
        #[arg(short, long)] target: String,
        /// scp destination like user@host:/remote/dir/ or just user@host (uses ~/received/)
        #[arg(short, long)] dest: String,
        /// Optional: rename file on destination
        #[arg(long)] name: Option<String>,
        /// Optional: ssh -i identity
        #[arg(long)] identity: Option<PathBuf>,
        /// Optional: SSH port
        #[arg(long, default_value = "22")] port: u16,
        /// Optional: DB path for lookup
        #[arg(long, default_value = "databank/dnassf.db")] db: PathBuf,
    },
    List {
        #[arg(long, default_value = "databank/dnassf.db")] db: PathBuf,
        #[arg(long, default_value = "100")] limit: usize,
        /// Optional: filter by file_id pattern
        #[arg(long)] filter: Option<String>,
    },
    Receive {
        /// Directory to store received .dnassf files
        #[arg(long, default_value = "received")] receive_dir: PathBuf,
        /// SQLite database path (created if missing)
        #[arg(long, default_value = "received/dnassf.db")] db: PathBuf,
        /// Path to the received .dnassf file to import
        #[arg(short, long)] file: PathBuf,
    },
    SshTunnel {
        /// Remote host (user@host)
        #[arg(short, long)] remote: String,
        /// Local port for tunnel (default 8443)
        #[arg(long, default_value = "8443")] local_port: u16,
        /// Remote port (default 18443 - unwrapper service)
        #[arg(long, default_value = "18443")] remote_port: u16,
        /// Optional: ssh -i identity
        #[arg(long)] identity: Option<PathBuf>,
    },
    Verify {
        #[arg(short, long)] input: PathBuf,
        #[arg(long, value_parser = parse_hex32)] x25519_secret: Option<String>,
        #[arg(long)] unwrap_url: Option<String>,
        #[arg(long)] mtls_cert: Option<PathBuf>,
        #[arg(long)] mtls_key: Option<PathBuf>,
        #[arg(long)] ca_cert: Option<PathBuf>,
    },
    
    /// Workspace management commands
    #[command(subcommand)]
    Workspace(WorkspaceCmd),
    
    /// Auto-encrypt with encoding detection and smart naming
    EncryptAuto {
        /// Input file (any encoding: UTF-8, UTF-16, ASCII)
        #[arg(short, long)]
        input: PathBuf,
        
        /// Enable compression
        #[arg(long)]
        compress: bool,
        
        /// Enable DNA 2-bit encoding
        #[arg(long)]
        dna2bit: bool,
        
        /// Preserve original file format (do not extract raw bases)
        #[arg(long)]
        preserve_format: bool,
        
        /// Optional custom file ID
        #[arg(long)]
        file_id: Option<String>,
        
        /// Recipient's Age public key for secure key wrapping (optional)
        #[arg(long)]
        recipient_age_pub: Option<String>,
    },
    
    /// Share encrypted file via SSH/SCP
    Share {
        /// File to share (path or name from databank)
        #[arg(short, long)]
        file: String,
        
        /// Recipient SSH host (user@host)
        #[arg(long)]
        recipient: String,
        
        /// Recipient's Age public key for key wrapping
        #[arg(long)]
        recipient_age_pub: String,
        
        /// SSH private key path
        #[arg(long, default_value = "~/.ssh/id_ed25519")]
        ssh_key: PathBuf,
        
        /// SSH port
        #[arg(long, default_value = "22")]
        ssh_port: u16,
    },
    
    /// List files in databank
    ListDatabank {
        /// Filter by filename
        #[arg(long)]
        filter: Option<String>,
        
        /// Show detailed information
        #[arg(long)]
        detailed: bool,
    },
}

#[derive(Subcommand)]
enum WorkspaceCmd {
    /// Create a new encrypted workspace
    Create {
        /// Output workspace file path
        #[arg(short, long)] output: PathBuf,
        /// Workspace name
        #[arg(long)] name: Option<String>,
        /// Owner name (default: current user)
        #[arg(long)] owner: Option<String>,
        /// Recipient X25519 public key (hex). If omitted, generates demo keypair
        #[arg(long, value_parser = parse_hex32)] recipient_x25519_pub: Option<String>,
        /// Payload serializer: bincode (default), msgpack, or protobuf
        #[arg(long, default_value = "bincode")] serializer: String,
        /// Custom work directory for temp files
        #[arg(long)] work_dir: Option<PathBuf>,
    },
    
    /// Add a sequence to workspace
    AddSeq {
        /// Workspace file path
        #[arg(short, long)] workspace: PathBuf,
        /// Input sequence file (FASTA, FASTQ, GenBank, or raw DNA text file)
        #[arg(short, long)] input: PathBuf,
        /// Sequence label (default: filename)
        #[arg(long)] label: Option<String>,
        /// X25519 secret key for decryption
        #[arg(long, value_parser = parse_hex32)] x25519_secret: Option<String>,
        /// Remote unwrapper URL
        #[arg(long)] unwrap_url: Option<String>,
        #[arg(long)] mtls_cert: Option<PathBuf>,
        #[arg(long)] mtls_key: Option<PathBuf>,
        #[arg(long)] ca_cert: Option<PathBuf>,
        /// Custom work directory
        #[arg(long)] work_dir: Option<PathBuf>,
    },
    
    /// List sequences in workspace
    List {
        /// Workspace file path
        #[arg(short, long)] workspace: PathBuf,
        /// X25519 secret key for decryption
        #[arg(long, value_parser = parse_hex32)] x25519_secret: Option<String>,
        /// Remote unwrapper URL
        #[arg(long)] unwrap_url: Option<String>,
        #[arg(long)] mtls_cert: Option<PathBuf>,
        #[arg(long)] mtls_key: Option<PathBuf>,
        #[arg(long)] ca_cert: Option<PathBuf>,
        /// Custom work directory
        #[arg(long)] work_dir: Option<PathBuf>,
    },
    
    /// Add attachment to workspace
    Attach {
        /// Workspace file path
        #[arg(short, long)] workspace: PathBuf,
        /// Attachment file path
        #[arg(short, long)] file: PathBuf,
        /// MIME type (auto-detected if omitted)
        #[arg(long)] mime: Option<String>,
        /// X25519 secret key for decryption
        #[arg(long, value_parser = parse_hex32)] x25519_secret: Option<String>,
        /// Remote unwrapper URL
        #[arg(long)] unwrap_url: Option<String>,
        #[arg(long)] mtls_cert: Option<PathBuf>,
        #[arg(long)] mtls_key: Option<PathBuf>,
        #[arg(long)] ca_cert: Option<PathBuf>,
        /// Custom work directory
        #[arg(long)] work_dir: Option<PathBuf>,
    },
    
    /// Export SQLite database from workspace
    ExportDb {
        /// Workspace file path
        #[arg(short, long)] workspace: PathBuf,
        /// Output database file path
        #[arg(short, long)] output: PathBuf,
        /// X25519 secret key for decryption
        #[arg(long, value_parser = parse_hex32)] x25519_secret: Option<String>,
        /// Remote unwrapper URL
        #[arg(long)] unwrap_url: Option<String>,
        #[arg(long)] mtls_cert: Option<PathBuf>,
        #[arg(long)] mtls_key: Option<PathBuf>,
        #[arg(long)] ca_cert: Option<PathBuf>,
        /// Custom work directory
        #[arg(long)] work_dir: Option<PathBuf>,
    },
    
    /// Show workspace info
    Info {
        /// Workspace file path
        #[arg(short, long)] workspace: PathBuf,
        /// X25519 secret key for decryption
        #[arg(long, value_parser = parse_hex32)] x25519_secret: Option<String>,
        /// Remote unwrapper URL
        #[arg(long)] unwrap_url: Option<String>,
        #[arg(long)] mtls_cert: Option<PathBuf>,
        #[arg(long)] mtls_key: Option<PathBuf>,
        #[arg(long)] ca_cert: Option<PathBuf>,
        /// Custom work directory
        #[arg(long)] work_dir: Option<PathBuf>,
    },
    
    /// Extract sequence from workspace
    ExtractSeq {
        /// Workspace file path
        #[arg(short, long)] workspace: PathBuf,
        /// Sequence ID or label
        #[arg(short, long)] id: String,
        /// Output file path
        #[arg(short, long)] output: PathBuf,
        /// Output format: fasta, fastq, or raw
        #[arg(long, default_value = "fasta")] format: String,
        /// X25519 secret key for decryption
        #[arg(long, value_parser = parse_hex32)] x25519_secret: Option<String>,
        /// Remote unwrapper URL
        #[arg(long)] unwrap_url: Option<String>,
        #[arg(long)] mtls_cert: Option<PathBuf>,
        #[arg(long)] mtls_key: Option<PathBuf>,
        #[arg(long)]ca_cert: Option<PathBuf>,
        /// Custom work directory
        #[arg(long)] work_dir: Option<PathBuf>,
    },
}

fn parse_hex32(s: &str) -> Result<String, String> {
    let s = s.trim();
    let bytes = hex::decode(s).map_err(|e| e.to_string())?;
    if bytes.len() != 32 { return Err("must be 32 bytes hex".into()); }
    Ok(s.to_string())
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt().with_env_filter("info").init();
    let cli = Cli::parse();

    match cli.cmd {
        Cmd::Serve { tls_cert, tls_key, client_ca, keys_dir, bind } => {
            serve_unwrapper(tls_cert, tls_key, client_ca, keys_dir, bind).await?;
        }
        Cmd::Encrypt { input, output, recipient_x25519_pub, compress, dna2bit, file_id, uploader, notes } => {
            let data = fs::read(&input).context("read input")?;
            let mut flags = Flags::from_byte(0);
            if compress { flags.compressed = true; }
            if dna2bit { flags.dna_2bit = true; }

            let now = OffsetDateTime::now_utc().format(&time::format_description::well_known::Rfc3339).unwrap();
            let recip_bytes = hex::decode(recipient_x25519_pub.clone()).unwrap();
            let fp = fingerprint_x25519(&recip_bytes);

            let header = HeaderV1 {
                file_id: file_id.unwrap_or_else(|| input.file_name().unwrap().to_string_lossy().into()),
                created_at: now,
                uploader: uploader.unwrap_or_else(|| whoami::username()),
                key_fingerprint: fp.clone(),
                sym_algo: "AES-256-GCM".into(),
                kdf: "HKDF-SHA256".into(),
                dna_encoding: if dna2bit { "2bit_packed".into() } else { "raw".into() },
                dna_length: 0,
                constraints: Constraints { gc_min: None, gc_max: None, max_homopolymer: None },
                policy: Policy { unwrap_requires: None },
                notes,
            };

            let out = create_dnassf(&data, &recip_bytes, KeyWrapMode::X25519Seal, flags, header)?;
            fs::write(&output, &out)?;
            
            // Audit logging removed - audit module is private
            // TODO: Re-enable if audit module is made public
            /*
            if let Ok(audit_path) = std::env::var("DNASSF_AUDIT_PATH") {
                let hash = blake3::hash(&out);
                let now = OffsetDateTime::now_utc().format(&time::format_description::well_known::Rfc3339).unwrap();
                let rec = audit::AuditRecord {
                    file_hash: &format!("blake3:{}", hash.to_hex()),
                    file_id: output.file_name().unwrap().to_string_lossy().as_ref(),
                    action: "create",
                    user: &whoami::username(),
                    key_fp: "x25519",
                    host: &whoami::hostname(),
                    ts: &now,
                    result: "ok",
                    reason: None,
                    mfa: None,
                };
                let _ = audit::append_jsonl(audit_path, &rec);
            }
            */
            
            println!("✓ Encrypted: {} -> {}", input.display(), output.display());
            println!("  Fingerprint: {}", fp);
        }
        Cmd::Decrypt { input, output, x25519_secret, unwrap_url, mtls_cert, mtls_key, ca_cert } => {
            let file = fs::read(&input).context("read file")?;
            let pt = if let Some(hexsk) = x25519_secret {
                let sk_vec = hex::decode(hexsk).unwrap();
                let sk: [u8;32] = sk_vec.as_slice().try_into().unwrap();
                open_dnassf(&file, KeySource::X25519Secret(&sk))?
            } else if let (Some(url), Some(cert), Some(key), Some(ca)) = (unwrap_url, mtls_cert, mtls_key, ca_cert) {
                let cc = fs::read(cert)?;
                let ck = fs::read(key)?;
                let ca = fs::read(ca)?;
                open_dnassf(&file, KeySource::RemoteService { url, mtls_client_cert: cc, mtls_client_key: ck, ca_cert: ca })?
            } else {
                anyhow::bail!("Provide either --x25519_secret or --unwrap_url with --mtls-cert/--mtls-key/--ca-cert")
            };
            fs::write(output, pt)?;
        }
        Cmd::Fasta2Dnassf { input, output, recipient_x25519_pub } => {
            // Read FASTA and extract bases
            let text = fs::read_to_string(&input).context("read fasta")?;
            let (bases, has_u) = fasta_extract_bases(&text);
            if has_u { println!("ℹ️  Detected RNA sequence (U→T conversion for storage)"); }
            // Hash bases (SHA-512) for integrity metadata
            let hash = Sha512::digest(&bases);

            // Header
            let now = OffsetDateTime::now_utc().format(&time::format_description::well_known::Rfc3339).unwrap();
            let notes = Some(format!("sha512:{}", hex::encode(hash))); 

            // Decide recipient
            let (recip_pub, fp, demo_secret) = if let Some(hexpub) = recipient_x25519_pub {
                let b = hex::decode(hexpub).unwrap();
                let fp = fingerprint_x25519(&b);
                (b, fp, None)
            } else {
                let sk = x25519_dalek::StaticSecret::random_from_rng(rand::rngs::OsRng);
                let pk = x25519_dalek::PublicKey::from(&sk);
                let pubhex = hex::encode(pk.as_bytes());
                let fp = fingerprint_x25519(pk.as_bytes());
                eprintln!("⚠️  WARNING: Secret key displayed only once!");
                eprintln!("⚠️  Save immediately - cannot be recovered!");
                eprintln!("[demo] generated recipient X25519 keypair:");
                eprintln!("  pub: {}", pubhex);
                eprintln!("  sec: {}", hex::encode(sk.as_bytes()));
                eprintln!("  fp:  {}", fp);
                eprintln!("\n🔒 Store securely in a password manager or wrap it.");
                (pk.as_bytes().to_vec(), fp, Some(hex::encode(sk.as_bytes())))
            };

            // Flags: compress=false, dna2bit=true
            let mut flags = Flags::from_byte(0);
            flags.dna_2bit = true;

            let header = HeaderV1 {
                file_id: input.file_name().unwrap().to_string_lossy().into(),
                created_at: now,
                uploader: whoami::username(),
                key_fingerprint: fp.clone(),
                sym_algo: "AES-256-GCM".into(),
                kdf: "HKDF-SHA256".into(),
                dna_encoding: "2bit_packed".into(),
                dna_length: 0,
                constraints: Constraints { gc_min: None, gc_max: None, max_homopolymer: None },
                policy: Policy { unwrap_requires: None },
                notes,
            };

            // Use library create; it packs 2bit internally from ASCII bases
            let out = create_dnassf(&bases, &recip_pub, KeyWrapMode::X25519Seal, flags, header)?;
            fs::write(&output, &out)?;

            // Print structure summary
            print_dnassf_summary(&out, &fp);
            if let Some(sec) = demo_secret { eprintln!("[demo] save this secret to decrypt later: {}", sec); }
        }
        Cmd::Fastq2Dnassf { input, output, recipient_x25519_pub } => {
            let text = fs::read_to_string(&input).context("read fastq")?;
            let (bases, has_u) = fastq_extract_bases(&text)?;
            if has_u { println!("ℹ️  Detected RNA sequence (U→T conversion for storage)"); }
            let hash = Sha512::digest(&bases);
            let now = OffsetDateTime::now_utc().format(&time::format_description::well_known::Rfc3339).unwrap();
            let notes = Some(format!("sha512:{}", hex::encode(hash)));
            let (recip_pub, fp, demo_secret) = select_or_generate_recipient(recipient_x25519_pub)?;
            let mut flags = Flags::from_byte(0); flags.dna_2bit = true;
            let header = HeaderV1 {
                file_id: input.file_name().unwrap().to_string_lossy().into(),
                created_at: now,
                uploader: whoami::username(),
                key_fingerprint: fp.clone(),
                sym_algo: "AES-256-GCM".into(),
                kdf: "HKDF-SHA256".into(),
                dna_encoding: "2bit_packed".into(),
                dna_length: 0,
                constraints: Constraints { gc_min: None, gc_max: None, max_homopolymer: None },
                policy: Policy { unwrap_requires: None },
                notes,
            };
            let out = create_dnassf(&bases, &recip_pub, KeyWrapMode::X25519Seal, flags, header)?;
            fs::write(&output, &out)?;
            print_dnassf_summary(&out, &fp);
            if let Some(sec) = demo_secret { eprintln!("[demo] save this secret to decrypt later: {}", sec); }
        }
        Cmd::Genbank2Dnassf { input, output, recipient_x25519_pub } => {
            let text = fs::read_to_string(&input).context("read genbank")?;
            let (bases, has_u) = genbank_extract_bases(&text);
            if has_u { println!("ℹ️  Detected RNA sequence (U→T conversion for storage)"); }
            let hash = Sha512::digest(&bases);
            let now = OffsetDateTime::now_utc().format(&time::format_description::well_known::Rfc3339).unwrap();
            let notes = Some(format!("sha512:{}", hex::encode(hash)));
            let (recip_pub, fp, demo_secret) = select_or_generate_recipient(recipient_x25519_pub)?;
            let mut flags = Flags::from_byte(0); flags.dna_2bit = true;
            let header = HeaderV1 {
                file_id: input.file_name().unwrap().to_string_lossy().into(),
                created_at: now,
                uploader: whoami::username(),
                key_fingerprint: fp.clone(),
                sym_algo: "AES-256-GCM".into(),
                kdf: "HKDF-SHA256".into(),
                dna_encoding: "2bit_packed".into(),
                dna_length: 0,
                constraints: Constraints { gc_min: None, gc_max: None, max_homopolymer: None },
                policy: Policy { unwrap_requires: None },
                notes,
            };
            let out = create_dnassf(&bases, &recip_pub, KeyWrapMode::X25519Seal, flags, header)?;
            fs::write(&output, &out)?;
            print_dnassf_summary(&out, &fp);
            if let Some(sec) = demo_secret { eprintln!("[demo] save this secret to decrypt later: {}", sec); }
        }
        Cmd::ToDnassf { input, output, recipient_x25519_pub } => {
            let text = fs::read_to_string(&input).context("read input")?;
            let fmt = detect_format(&text);
            let (bases, has_u) = match fmt {
                FileFmt::Fasta => fasta_extract_bases(&text),
                FileFmt::Fastq => fastq_extract_bases(&text)?,
                FileFmt::Genbank => genbank_extract_bases(&text),
            };
            if has_u { println!("ℹ️  Detected RNA sequence (U→T conversion for storage)"); }
            let hash = Sha512::digest(&bases);
            let now = OffsetDateTime::now_utc().format(&time::format_description::well_known::Rfc3339).unwrap();
            let notes = Some(format!("sha512:{}", hex::encode(hash)));
            let (recip_pub, fp, demo_secret) = select_or_generate_recipient(recipient_x25519_pub)?;
            let mut flags = Flags::from_byte(0); flags.dna_2bit = true;
            let header = HeaderV1 {
                file_id: input.file_name().unwrap().to_string_lossy().into(),
                created_at: now,
                uploader: whoami::username(),
                key_fingerprint: fp.clone(),
                sym_algo: "AES-256-GCM".into(),
                kdf: "HKDF-SHA256".into(),
                dna_encoding: "2bit_packed".into(),
                dna_length: 0,
                constraints: Constraints { gc_min: None, gc_max: None, max_homopolymer: None },
                policy: Policy { unwrap_requires: None },
                notes,
            };
            let out = create_dnassf(&bases, &recip_pub, KeyWrapMode::X25519Seal, flags, header)?;
            fs::write(&output, &out)?;
            print_dnassf_summary(&out, &fp);
            if let Some(sec) = demo_secret { eprintln!("[demo] save this secret to decrypt later: {}", sec); }
        }
        Cmd::Dnassf2Fasta { input, output, x25519_secret } => {
            let file = fs::read(&input).context("read file")?;
            let sk_vec = hex::decode(x25519_secret).unwrap();
            let sk: [u8;32] = sk_vec.as_slice().try_into().unwrap();
            let (pt, header) = decrypt_and_read_header(&file, KeySource::X25519Secret(&sk))?;
            verify_sha512(&pt, header.notes.as_deref());
            if header.dna_encoding == "preserved" {
                fs::write(output, pt)?;
            } else {
                let mut fasta = Vec::new();
                fasta.extend_from_slice(b">recovered\n");
                for chunk in pt.chunks(60) { fasta.extend_from_slice(chunk); fasta.push(b'\n'); }
                fs::write(output, fasta)?;
            }
        }
        Cmd::Dnassf2Fastq { input, output, x25519_secret } => {
            let file = fs::read(&input).context("read file")?;
            let sk_vec = hex::decode(x25519_secret).unwrap();
            let sk: [u8;32] = sk_vec.as_slice().try_into().unwrap();
            let (pt, header) = decrypt_and_read_header(&file, KeySource::X25519Secret(&sk))?;
            verify_sha512(&pt, header.notes.as_deref());
            if header.dna_encoding == "preserved" {
                fs::write(output, pt)?;
            } else {
                let mut out = Vec::new();
                out.extend_from_slice(b"@recovered\n");
                for chunk in pt.chunks(80) { out.extend_from_slice(chunk); out.push(b'\n'); }
                out.extend_from_slice(b"+\n");
                for chunk in pt.chunks(80) { out.extend(std::iter::repeat(b'I').take(chunk.len())); out.push(b'\n'); }
                fs::write(output, out)?;
            }
        }
        Cmd::FromDnassf { input, output, x25519_secret, unwrap_url, mtls_cert, mtls_key, ca_cert, format } => {
            let file = fs::read(&input).context("read file")?;
            let (pt, header) = if let Some(sk_arr) = opt_hex32_to_arr(x25519_secret.as_deref())? {
                decrypt_and_read_header(&file, KeySource::X25519Secret(&sk_arr))?
            } else if let (Some(url), Some(cert), Some(key), Some(ca)) = (unwrap_url, mtls_cert, mtls_key, ca_cert) {
                let cc = fs::read(cert)?; let ck = fs::read(key)?; let ca = fs::read(ca)?;
                decrypt_and_read_header(&file, KeySource::RemoteService { url, mtls_client_cert: cc, mtls_client_key: ck, ca_cert: ca })?
            } else {
                anyhow::bail!("Provide either --x25519_secret or --unwrap_url with --mtls-cert/--mtls-key/--ca-cert")
            };
            verify_sha512(&pt, header.notes.as_deref());
            
            if header.dna_encoding == "preserved" {
                fs::write(output, pt)?;
            } else {
                match format.as_str() {
                    "fasta" => {
                        let mut fasta = Vec::new();
                        fasta.extend_from_slice(b">recovered\n");
                        for chunk in pt.chunks(60) { fasta.extend_from_slice(chunk); fasta.push(b'\n'); }
                        fs::write(output, fasta)?;
                    }
                    "fastq" => {
                        let mut outv = Vec::new();
                        outv.extend_from_slice(b"@recovered\n");
                        for chunk in pt.chunks(80) { outv.extend_from_slice(chunk); outv.push(b'\n'); }
                        outv.extend_from_slice(b"+\n");
                        for chunk in pt.chunks(80) { outv.extend(std::iter::repeat(b'I').take(chunk.len())); outv.push(b'\n'); }
                        fs::write(output, outv)?;
                    }
                    _ => anyhow::bail!("unsupported --format; use fasta or fastq"),
                }
            }
        }
        Cmd::Inspect { input } => {
            let bytes = fs::read(&input).context("read file")?;
            print_header_only(&bytes)?;
        }
        Cmd::One { input, store_dir, db, recipient_x25519_pub, file_id: custom_file_id, notes: custom_notes } => {
            fs::create_dir_all(&store_dir).ok();
            fs::create_dir_all(db.parent().unwrap_or(&store_dir)).ok();
            let mut conn = Connection::open(&db)?;
            init_db(&mut conn)?;

            // Read source: raw DNA text, file path, or stdin
            let (bases, file_id) = if input == "-" {
                use std::io::{Read};
                let mut buf = String::new();
                std::io::stdin().read_to_string(&mut buf)?;
                let bases = smart_extract_bases(&buf)?;
                (bases, custom_file_id.unwrap_or_else(|| "stdin".to_string()))
            } else if std::path::Path::new(&input).exists() {
                // File path
                let text = fs::read_to_string(&input).context("read input")?;
                let bases = smart_extract_bases(&text)?;
                let default_id = PathBuf::from(&input).file_name().unwrap().to_string_lossy().to_string();
                (bases, custom_file_id.unwrap_or(default_id))
            } else {
                // Treat as raw DNA text
                let bases = smart_extract_bases(&input)?;
                (bases, custom_file_id.unwrap_or_else(|| format!("raw-{}", uuid::Uuid::new_v4())))
            };

            if bases.is_empty() {
                anyhow::bail!("No valid DNA bases found in input");
            }

            let hash = Sha512::digest(&bases);
            let now = OffsetDateTime::now_utc().format(&time::format_description::well_known::Rfc3339).unwrap();
            let integrity_note = format!("sha512:{}", hex::encode(hash));
            let notes = if let Some(n) = custom_notes {
                Some(format!("{} | {}", integrity_note, n))
            } else {
                Some(integrity_note)
            };
            let (recip_pub, fp, demo_secret) = select_or_generate_recipient(recipient_x25519_pub)?;
            let mut flags = Flags::from_byte(0); flags.dna_2bit = true;
            let header = HeaderV1 {
                file_id: file_id.clone(),
                created_at: now.clone(),
                uploader: whoami::username(),
                key_fingerprint: fp.clone(),
                sym_algo: "AES-256-GCM".into(),
                kdf: "HKDF-SHA256".into(),
                dna_encoding: "2bit_packed".into(),
                dna_length: 0,
                constraints: Constraints { gc_min: None, gc_max: None, max_homopolymer: None },
                policy: Policy { unwrap_requires: None },
                notes,
            };
            let dnassf_bytes = create_dnassf(&bases, &recip_pub, KeyWrapMode::X25519Seal, flags, header)?;
            let fname = format!("{}-{}.dnassf", uuid::Uuid::new_v4(), sanitize_filename(&file_id));
            let path = store_dir.join(&fname);
            fs::write(&path, &dnassf_bytes)?;

            // Insert DB row
            let sha = blake3::hash(&dnassf_bytes).to_hex().to_string();
            conn.execute(
                "INSERT INTO files(file_id, path, key_fp, file_hash, created_at, base_count) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![file_id, path.to_string_lossy(), fp, format!("blake3:{}", sha), now, bases.len() as i64],
            )?;
            let rowid = conn.last_insert_rowid();
            println!("✓ Stored in databank:");
            println!("  ID: {}", rowid);
            println!("  File: {}", path.display());
            println!("  Bases: {}", bases.len());
            println!("  Hash: blake3:{}", &sha[..16]);
            if let Some(sec) = demo_secret { 
                eprintln!("\n[DEMO MODE] Generated keypair:");
                eprintln!("  Secret key: {}", sec);
                eprintln!("  ⚠ Save this secret to decrypt later!");
            }
        }
        Cmd::Send { target, dest, name, identity, port, db } => {
            // Resolve file path from target: if numeric, lookup in DB; else treat as path
            let path = if let Ok(id) = target.parse::<i64>() {
                let conn = Connection::open(&db)?;
                let mut stmt = conn.prepare("SELECT path FROM files WHERE id=?1")?;
                let p: String = stmt.query_row(params![id], |r| r.get(0))?;
                PathBuf::from(p)
            } else { PathBuf::from(&target) };
            
            if !path.exists() {
                anyhow::bail!("File not found: {}", path.display());
            }

            let file_name = name.unwrap_or_else(|| path.file_name().unwrap().to_string_lossy().to_string());
            
            // Parse destination: if no path specified, use ~/received/
            let full_dest = if dest.contains(':') {
                dest.clone()
            } else {
                format!("{}:~/received/", dest)
            };

            println!("Sending {} to {}...", path.display(), full_dest);
            
            let mut cmd = std::process::Command::new("scp");
            if let Some(idfile) = identity { cmd.arg("-i").arg(idfile); }
            if port != 22 { cmd.arg("-P").arg(port.to_string()); }
            cmd.arg(&path).arg(format!("{}{}", full_dest.trim_end_matches('/'), if full_dest.ends_with('/') { file_name.clone() } else { format!("/{}", file_name) }));
            
            let status = cmd.status().context("failed to run scp")?;
            if !status.success() { anyhow::bail!("scp failed"); }
            
            println!("✓ Sent successfully:");
            println!("  File: {}", path.display());
            println!("  Destination: {}", full_dest);
            println!("\nℹ To decrypt on remote host:");
            println!("  1. Set up SSH tunnel: ssh -L 8443:127.0.0.1:18443 user@unwrap-host");
            println!("  2. Use: dnassf-cli decrypt -i {} -o output.txt --unwrap-url https://localhost:8443 --mtls-cert client.pem --mtls-key client.key --ca-cert ca.pem", file_name);
        }
        Cmd::List { db, limit, filter } => {
            let conn = Connection::open(&db)?;
            let (query, params_vec): (String, Vec<Box<dyn rusqlite::ToSql>>) = if let Some(f) = filter {
                ("SELECT id,file_id,path,key_fp,file_hash,created_at,base_count FROM files WHERE file_id LIKE ?1 ORDER BY id DESC LIMIT ?2".to_string(),
                 vec![Box::new(format!("%{}%", f)), Box::new(limit as i64)])
            } else {
                ("SELECT id,file_id,path,key_fp,file_hash,created_at,base_count FROM files ORDER BY id DESC LIMIT ?1".to_string(),
                 vec![Box::new(limit as i64)])
            };
            
            let mut stmt = conn.prepare(&query)?;
            let rows = stmt.query_map(rusqlite::params_from_iter(params_vec.iter()), |r| {
                Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, 
                    r.get::<_, String>(3)?, r.get::<_, String>(4)?, r.get::<_, String>(5)?,
                    r.get::<_, Option<i64>>(6)?))
            })?;
            
            println!("\n{:<5} | {:<30} | {:<20} | {:<15} | {:<10}", "ID", "File ID", "Hash", "Created", "Bases");
            println!("{}", "-".repeat(90));
            
            for row in rows.flatten() {
                let hash_short = if row.4.len() > 20 { &row.4[..20] } else { &row.4 };
                let created_short = if row.5.len() > 15 { &row.5[..15] } else { &row.5 };
                let bases_str = row.6.map(|b| b.to_string()).unwrap_or_else(|| "?".to_string());
                println!("{:<5} | {:<30} | {:<20} | {:<15} | {:<10}", row.0, 
                    truncate(&row.1, 30), hash_short, created_short, bases_str);
            }
        }
        Cmd::Receive { receive_dir, db, file } => {
            fs::create_dir_all(&receive_dir).ok();
            fs::create_dir_all(db.parent().unwrap_or(&receive_dir)).ok();
            let mut conn = Connection::open(&db)?;
            init_db(&mut conn)?;

            if !file.exists() {
                anyhow::bail!("File not found: {}", file.display());
            }

            // Read and parse the .dnassf file header
            let bytes = fs::read(&file)?;
            let header_info = extract_header_info(&bytes)?;
            
            // Copy to receive directory with unique name
            let fname = file.file_name().unwrap().to_string_lossy();
            let dest_path = receive_dir.join(&*fname);
            fs::copy(&file, &dest_path)?;

            // Insert into database
            let sha = blake3::hash(&bytes).to_hex().to_string();
            let now = OffsetDateTime::now_utc().format(&time::format_description::well_known::Rfc3339).unwrap();
            conn.execute(
                "INSERT INTO files(file_id, path, key_fp, file_hash, created_at, base_count) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![header_info.file_id, dest_path.to_string_lossy(), header_info.key_fp, 
                        format!("blake3:{}", sha), now, header_info.dna_length as i64],
            )?;
            let rowid = conn.last_insert_rowid();
            
            println!("✓ Received and stored:");
            println!("  ID: {}", rowid);
            println!("  File: {}", dest_path.display());
            println!("  Original: {}", header_info.file_id);
            println!("  Bases: {}", header_info.dna_length);
            println!("  Uploader: {}", header_info.uploader);
        }
        Cmd::SshTunnel { remote, local_port, remote_port, identity } => {
            println!("Setting up SSH tunnel for secure unwrapping...");
            println!("  Local port: {}", local_port);
            println!("  Remote: {} (port {})", remote, remote_port);
            println!();
            
            let mut cmd = std::process::Command::new("ssh");
            cmd.arg("-L").arg(format!("{}:127.0.0.1:{}", local_port, remote_port));
            if let Some(idfile) = identity { cmd.arg("-i").arg(idfile); }
            cmd.arg(&remote);
            
            println!("Running: ssh -L {}:127.0.0.1:{} {}", local_port, remote_port, remote);
            println!("\nℹ Keep this tunnel open in another terminal.");
            println!("  Then use: --unwrap-url https://localhost:{}", local_port);
            println!();
            
            let status = cmd.status().context("failed to run ssh")?;
            if !status.success() { anyhow::bail!("ssh tunnel failed"); }
        }
        Cmd::Verify { input, x25519_secret, unwrap_url, mtls_cert, mtls_key, ca_cert } => {
            let file = fs::read(&input).context("read file")?;
            let (pt, header) = if let Some(hexsk) = x25519_secret {
                let sk_vec = hex::decode(hexsk).unwrap();
                let sk: [u8;32] = sk_vec.as_slice().try_into().unwrap();
                decrypt_and_read_header(&file, KeySource::X25519Secret(&sk))?
            } else if let (Some(url), Some(cert), Some(key), Some(ca)) = (unwrap_url, mtls_cert, mtls_key, ca_cert) {
                let cc = fs::read(cert)?; let ck = fs::read(key)?; let ca = fs::read(ca)?;
                decrypt_and_read_header(&file, KeySource::RemoteService { url, mtls_client_cert: cc, mtls_client_key: ck, ca_cert: ca })?
            } else {
                anyhow::bail!("Provide either --x25519_secret or --unwrap_url with --mtls-cert/--mtls-key/--ca-cert")
            };
            verify_sha512(&pt, header.notes.as_deref());
            println!("verify: ok (decryption + integrity)\nlen={} bytes", pt.len());
        }
        
        Cmd::Workspace(ws_cmd) => {
            match ws_cmd {
                WorkspaceCmd::Create { output, name, owner, recipient_x25519_pub, serializer, work_dir } => {
                    // Parse serializer
                    let ser = match serializer.as_str() {
                        "bincode" => Serializer::Bincode,
                        "msgpack" => Serializer::MessagePack,
                        "protobuf" => Serializer::Protobuf,
                        _ => anyhow::bail!("Invalid serializer. Use: bincode, msgpack, or protobuf"),
                    };
                    
                    // Select or generate recipient key
                    let (recip_pub, fp, demo_secret) = select_or_generate_recipient(recipient_x25519_pub)?;
                    
                    // Create workspace
                    let workspace_name = name.unwrap_or_else(|| {
                        output.file_stem()
                            .and_then(|s| s.to_str())
                            .unwrap_or("workspace")
                            .to_string()
                    });
                    let owner_name = owner.unwrap_or_else(|| whoami::username());
                    
                    let _ws = Workspace::create(
                        &output,
                        &owner_name,
                        &workspace_name,
                        &recip_pub,
                        KeyWrapMode::X25519Seal,
                        ser,
                        work_dir,
                    )?;
                    
                    println!("✓ Created workspace:");
                    println!("  File: {}", output.display());
                    println!("  Name: {}", workspace_name);
                    println!("  Owner: {}", owner_name);
                    println!("  Serializer: {}", serializer);
                    println!("  Key fingerprint: {}", fp);
                    
                    if let Some(sec) = demo_secret {
                        eprintln!("\n[DEMO MODE] Generated keypair:");
                        eprintln!("  Secret key: {}", sec);
                        eprintln!("  ⚠ Save this secret to decrypt later!");
                    }
                }
                
                WorkspaceCmd::AddSeq { workspace, input, label, x25519_secret, unwrap_url, mtls_cert, mtls_key, ca_cert, work_dir } => {
                    // Prepare key source
                    let key_source = build_key_source(x25519_secret.as_deref(), unwrap_url, mtls_cert, mtls_key, ca_cert)?;
                    
                    // Load workspace
                    let mut ws = Workspace::load(&workspace, key_source, work_dir)?;
                    
                    // Read and parse sequence file
                    let text = fs::read_to_string(&input).context("read sequence file")?;
                    let bases = smart_extract_bases(&text)?;
                    
                    // Determine format and label
                    let fmt = detect_format(&text);
                    let format_str = match fmt {
                        FileFmt::Fasta => "fasta",
                        FileFmt::Fastq => "fastq",
                        FileFmt::Genbank => "genbank",
                    };
                    let seq_label = label.unwrap_or_else(|| input.file_name().unwrap().to_string_lossy().to_string());
                    
                    // Add to database
                    let conn = ws.db_connection()?;
                    let seq_id = dnassf::workspace::db::add_sequence(&conn, &seq_label, format_str, &bases)?;
                    drop(conn);
                    
                    // Save workspace
                    ws.save()?;
                    
                    println!("✓ Added sequence to workspace:");
                    println!("  ID: {}", seq_id);
                    println!("  Label: {}", seq_label);
                    println!("  Format: {}", format_str);
                    println!("  Bases: {}", bases.len());
                }
                
                WorkspaceCmd::List { workspace, x25519_secret, unwrap_url, mtls_cert, mtls_key, ca_cert, work_dir } => {
                    let key_source = build_key_source(x25519_secret.as_deref(), unwrap_url, mtls_cert, mtls_key, ca_cert)?;
                    let ws = Workspace::load(&workspace, key_source, work_dir)?;
                    
                    let conn = ws.db_connection()?;
                    let sequences = dnassf::workspace::db::list_sequences(&conn)?;
                    let attachments = dnassf::workspace::db::list_attachments(&conn)?;
                    
                    println!("\n=== Workspace: {} ===", ws.metadata().workspace_name);
                    println!("Owner: {}", ws.metadata().owner);
                    println!("Created: {}", ws.metadata().created_at);
                    println!("Updated: {}", ws.metadata().updated_at);
                    println!();
                    
                    println!("Sequences ({}):", sequences.len());
                    println!("{:<10} | {:<30} | {:<10} | {:<12} | {}", "ID", "Label", "Format", "Size (bytes)", "Created");
                    println!("{}", "-".repeat(90));
                    for seq in sequences {
                        println!("{:<10} | {:<30} | {:<10} | {:<12} | {}", 
                            truncate(&seq.id, 10), truncate(&seq.label, 30), seq.format, seq.size_bytes, truncate(&seq.created_at, 19));
                    }
                    
                    if !attachments.is_empty() {
                        println!();
                        println!("Attachments ({}):", attachments.len());
                        println!("{:<10} | {:<30} | {:<20} | {:<12} | {}", "ID", "Filename", "MIME", "Size (bytes)", "Created");
                        println!("{}", "-".repeat(90));
                        for att in attachments {
                            println!("{:<10} | {:<30} | {:<20} | {:<12} | {}", 
                                truncate(&att.id, 10), truncate(&att.filename, 30), truncate(&att.mime, 20), att.size_bytes, truncate(&att.created_at, 19));
                        }
                    }
                }
                
                WorkspaceCmd::Attach { workspace, file, mime, x25519_secret, unwrap_url, mtls_cert, mtls_key, ca_cert, work_dir } => {
                    let key_source = build_key_source(x25519_secret.as_deref(), unwrap_url, mtls_cert, mtls_key, ca_cert)?;
                    let mut ws = Workspace::load(&workspace, key_source, work_dir)?;
                    
                    // Read attachment
                    let data = fs::read(&file).context("read attachment")?;
                    let filename = file.file_name().unwrap().to_string_lossy().to_string();
                    
                    // Detect MIME type
                    let mime_type = mime.unwrap_or_else(|| {
                        match file.extension().and_then(|e| e.to_str()) {
                            Some("pdf") => "application/pdf",
                            Some("txt") => "text/plain",
                            Some("json") => "application/json",
                            Some("png") => "image/png",
                            Some("jpg") | Some("jpeg") => "image/jpeg",
                            Some("csv") => "text/csv",
                            _ => "application/octet-stream",
                        }.to_string()
                    });
                    
                    // Add to database
                    let conn = ws.db_connection()?;
                    let att_id = dnassf::workspace::db::add_attachment(&conn, &filename, &mime_type, &data)?;
                    drop(conn);
                    
                    // Save workspace
                    ws.save()?;
                    
                    println!("✓ Added attachment to workspace:");
                    println!("  ID: {}", att_id);
                    println!("  Filename: {}", filename);
                    println!("  MIME: {}", mime_type);
                    println!("  Size: {} bytes", data.len());
                }
                
                WorkspaceCmd::ExportDb { workspace, output, x25519_secret, unwrap_url, mtls_cert, mtls_key, ca_cert, work_dir } => {
                    let key_source = build_key_source(x25519_secret.as_deref(), unwrap_url, mtls_cert, mtls_key, ca_cert)?;
                    let ws = Workspace::load(&workspace, key_source, work_dir)?;
                    
                    // Copy database to output
                    fs::copy(ws.db_connection()?.path().unwrap(), &output)?;
                    
                    println!("✓ Exported database:");
                    println!("  From: {}", workspace.display());
                    println!("  To: {}", output.display());
                }
                
                WorkspaceCmd::Info { workspace, x25519_secret, unwrap_url, mtls_cert, mtls_key, ca_cert, work_dir } => {
                    let key_source = build_key_source(x25519_secret.as_deref(), unwrap_url, mtls_cert, mtls_key, ca_cert)?;
                    let ws = Workspace::load(&workspace, key_source, work_dir)?;
                    
                    let conn = ws.db_connection()?;
                    let seq_count = dnassf::workspace::db::list_sequences(&conn)?.len();
                    let att_count = dnassf::workspace::db::list_attachments(&conn)?.len();
                    
                    println!("\n=== Workspace Info ===");
                    println!("File: {}", workspace.display());
                    println!("Name: {}", ws.metadata().workspace_name);
                    println!("Owner: {}", ws.metadata().owner);
                    println!("Version: {}", ws.metadata().version);
                    println!("Serializer: {}", ws.metadata().serializer);
                    println!("Created: {}", ws.metadata().created_at);
                    println!("Updated: {}", ws.metadata().updated_at);
                    println!("Key fingerprint: {}", ws.metadata().key_fingerprint);
                    println!();
                    println!("Contents:");
                    println!("  Sequences: {}", seq_count);
                    println!("  Attachments: {}", att_count);
                    println!();
                    println!("Work directory: {}", ws.work_dir().display());
                }
                
                WorkspaceCmd::ExtractSeq { workspace, id, output, format, x25519_secret, unwrap_url, mtls_cert, mtls_key, ca_cert, work_dir } => {
                    let key_source = build_key_source(x25519_secret.as_deref(), unwrap_url, mtls_cert, mtls_key, ca_cert)?;
                    let ws = Workspace::load(&workspace, key_source, work_dir)?;
                    
                    let conn = ws.db_connection()?;
                    
                    // Try to find sequence by ID or label
                    let (label, _format, data) = dnassf::workspace::db::get_sequence(&conn, &id)
                        .or_else(|_| {
                            // Try searching by label
                            let sequences = dnassf::workspace::db::list_sequences(&conn)?;
                            sequences.into_iter()
                                .find(|s| s.label == id)
                                .ok_or_else(|| anyhow::anyhow!("Sequence not found: {}", id))
                                .and_then(|s| dnassf::workspace::db::get_sequence(&conn, &s.id))
                        })?;
                    
                    // Export in requested format
                    match format.as_str() {
                        "fasta" => {
                            let mut fasta = Vec::new();
                            fasta.extend_from_slice(format!(">{}\n", label).as_bytes());
                            for chunk in data.chunks(60) {
                                fasta.extend_from_slice(chunk);
                                fasta.push(b'\n');
                            }
                            fs::write(&output, fasta)?;
                        }
                        "fastq" => {
                            let mut fastq = Vec::new();
                            fastq.extend_from_slice(format!("@{}\n", label).as_bytes());
                            for chunk in data.chunks(80) {
                                fastq.extend_from_slice(chunk);
                                fastq.push(b'\n');
                            }
                            fastq.extend_from_slice(b"+\n");
                            for chunk in data.chunks(80) {
                                fastq.extend(std::iter::repeat(b'I').take(chunk.len()));
                                fastq.push(b'\n');
                            }
                            fs::write(&output, fastq)?;
                        }
                        "raw" => {
                            fs::write(&output, data)?;
                        }
                        _ => anyhow::bail!("Invalid format. Use: fasta, fastq, or raw"),
                    }
                    
                    println!("✓ Extracted sequence:");
                    println!("  Label: {}", label);
                    println!("  Format: {}", format);
                    println!("  Output: {}", output.display());
                }
            }
        }
        
        Cmd::EncryptAuto { input, compress, dna2bit, preserve_format, file_id, recipient_age_pub } => {
            if preserve_format && dna2bit {
                anyhow::bail!("Cannot use both --preserve-format and --dna2bit simultaneously.");
            }

            // 1. Auto-detect encoding and read file
            println!("📖 Reading file with auto-encoding detection...");
            let content = read_file_smart(&input)
                .context("Failed to read file with encoding detection")?;
            
            // 2. Extract DNA bases (auto-detect format) or preserve format
            let format_detected = detect_format(&content);
            let format_base_str = match format_detected {
                FileFmt::Fasta => "FASTA",
                FileFmt::Fastq => "FASTQ",
                FileFmt::Genbank => "GenBank",
            };

            let (bases, format_str) = if preserve_format {
                (content.clone().into_bytes(), format!("{} (Preserved)", format_base_str))
            } else {
                let bases = smart_extract_bases(&content)?;
                (bases, format_base_str.to_string())
            };
            
            println!("✓ Detected format: {}", format_str);
            if preserve_format {
                println!("✓ Preserving {} bytes of raw content", bases.len());
            } else {
                println!("✓ Extracted {} bases", bases.len());
            }
            
            // 3. Generate keypair
            let (recip_pub, fp, demo_secret) = select_or_generate_recipient(None)?;
            
            // 4. Set up encryption flags
            let mut flags = Flags::default();
            if compress { flags.compressed = true; }
            if dna2bit { flags.dna_2bit = true; }
            
            // 5. Create header with original filename
            let now = OffsetDateTime::now_utc()
                .format(&time::format_description::well_known::Rfc3339)
                .unwrap();
            let original_filename = input.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("unknown");
            
            let header = HeaderV1 {
                file_id: file_id.unwrap_or_else(|| original_filename.to_string()),
                created_at: now.clone(),
                uploader: whoami::username(),
                key_fingerprint: fp.clone(),
                sym_algo: "AES-256-GCM".into(),
                kdf: "HKDF-SHA256".into(),
                dna_encoding: if dna2bit { "2bit_packed".into() } else if preserve_format { "preserved".into() } else { "raw".into() },
                dna_length: 0,
                constraints: Constraints { gc_min: None, gc_max: None, max_homopolymer: None },
                policy: Policy { unwrap_requires: None },
                notes: Some(format!("Original: {}, Format: {}, RNA: U→T conversion", original_filename, format_str)),
            };
            
            // 6. Encrypt
            let encrypted = create_dnassf(&bases, &recip_pub, KeyWrapMode::X25519Seal, flags, header)?;
            
            // 7. Determine output paths
            let file_stem = input.file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("encrypted");
            
            // Create databank directory if it doesn't exist
            fs::create_dir_all("databank")?;
            
            // Output paths
            let dnassf_filename = format!("{}.dnassf", file_stem);
            let databank_dnassf = PathBuf::from("databank").join(&dnassf_filename);
            let databank_original = PathBuf::from("databank").join(original_filename);
            
            // Also save in same location as input
            let input_dir = input.parent().unwrap_or(Path::new("."));
            let local_dnassf = input_dir.join(&dnassf_filename);
            
            // 8. Save encrypted file (both locations)
            fs::write(&databank_dnassf, &encrypted)?;
            fs::write(&local_dnassf, &encrypted)?;
            
            // 9. Copy original to databank for reference
            fs::copy(&input, &databank_original)?;
            
            // 10. Add to database
            let db_path = PathBuf::from("databank/dnassf.db");
            let mut conn = Connection::open(&db_path)?;
            init_db(&mut conn)?;
            
            let hash = blake3::hash(&encrypted);
            conn.execute(
                "INSERT INTO files(file_id, path, key_fp, file_hash, created_at, base_count) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    original_filename,
                    databank_dnassf.to_string_lossy(),
                    fp,
                    format!("blake3:{}", hash.to_hex()),
                    now,
                    bases.len() as i64
                ],
            )?;
            let row_id = conn.last_insert_rowid();
            
            // 11. Print summary
            println!("\n✅ Encryption Complete!");
            println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
            println!("📁 Original file:  {}", input.display());
            println!("🔒 Encrypted file: {}", local_dnassf.display());
            println!("💾 Databank copy:  {}", databank_dnassf.display());
            println!("📋 Original copy:  {}", databank_original.display());
            println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
            println!("📊 Stats:");
            println!("   Format:     {}", format_str);
            println!("   Bases:      {}", bases.len());
            println!("   Compressed: {}", if compress { "Yes" } else { "No" });
            println!("   2-bit:      {}", if dna2bit { "Yes" } else { "No" });
            println!("   DB ID:      {}", row_id);
            println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
            
            // 12. Handle key wrapping if Age public key provided
            if let Some(ref age_pub_key) = recipient_age_pub {
                if let Some(ref secret_hex) = demo_secret {
                    // Convert hex secret to bytes
                    let secret_bytes = hex::decode(secret_hex)?;
                    let mut secret_key = [0u8; 32];
                    secret_key.copy_from_slice(&secret_bytes);
                    
                    // Wrap the key with Age public key
                    println!("\n🔐 Wrapping key with Age public key...");
                    let wrapped = key_wrap::wrap_key_with_age_pub(&secret_key, age_pub_key)
                        .context("Failed to wrap key with Age public key")?;
                    
                    // Save wrapped key
                    let key_filename = format!("{}.key.age", file_stem);
                    let databank_key = PathBuf::from("databank").join(&key_filename);
                    let local_key = input_dir.join(&key_filename);
                    
                    fs::write(&databank_key, &wrapped)?;
                    fs::write(&local_key, &wrapped)?;
                    
                    println!("✓ Wrapped key saved:");
                    println!("   Local:    {}", local_key.display());
                    println!("   Databank: {}", databank_key.display());
                    println!("\n🔒 Key Security:");
                    println!("   ✓ DNASSF key wrapped with Age encryption");
                    println!("   ✓ Safe to share .key.age file over network");
                    println!("   ✓ Only recipient's Age private key can unwrap");
                    println!("   ✓ Device-bound encryption enabled");
                }
            }
            
            if let Some(sec) = demo_secret {
                println!("\n🔑 IMPORTANT - Save this secret key:");
                println!("   {}", sec);
                println!("   ⚠️  You need this to decrypt the file!");
                
                if recipient_age_pub.is_some() {
                    println!("\n💡 TIP: The key is also wrapped in the .key.age file");
                    println!("   You can delete the raw key above for security");
                    println!("   The recipient can unwrap it with their Age key");
                }
            }
        }
        
        Cmd::Share { file, recipient, recipient_age_pub, ssh_key, ssh_port } => {
            println!("📤 Preparing to share file via SSH...");
            
            // 1. Find file in databank or filesystem
            let db_path = PathBuf::from("databank/dnassf.db");
            let mut conn = Connection::open(&db_path)
                .context("Failed to open databank")?;
            
            let file_path = find_file_in_databank(&conn, &file)?;
            println!("✓ Found file: {}", file_path.display());
            
            // 2. Check if wrapped key exists, create if needed
            let key_path = file_path.with_extension("dnassf.key.age");
            if !key_path.exists() {
                println!("🔑 Creating wrapped key...");
                println!("⚠️  Enter the DNASSF secret key for this file:");
                
                use std::io::{self, BufRead};
                let stdin = io::stdin();
                let mut secret_hex = String::new();
                stdin.lock().read_line(&mut secret_hex)?;
                let secret_hex = secret_hex.trim();
                
                let secret_bytes = hex::decode(secret_hex).context("Invalid hex secret")?;
                if secret_bytes.len() != 32 {
                    return Err(anyhow!("Secret must be 32 bytes (64 hex chars)"));
                }
                let mut secret_key = [0u8; 32];
                secret_key.copy_from_slice(&secret_bytes);
                
                let wrapped = key_wrap::wrap_key_with_age_pub(&secret_key, &recipient_age_pub)?;
                fs::write(&key_path, wrapped)?;
                println!("✓ Key wrapped and saved");
            } else {
                println!("✓ Using existing wrapped key");
            }
            
            // 3. Create manifest
            println!("📋 Creating manifest...");
            let manifest = manifest::Manifest::create(&file_path, &recipient_age_pub)?;
            let manifest_path = file_path.with_extension("dnassf.manifest.json");
            manifest.save(&manifest_path)?;
            println!("✓ Manifest created (SHA256: {}...)", &manifest.sha256[..16]);
            
            // 4. Parse recipient
            let (user, host) = parse_ssh_recipient(&recipient)?;
            
            // 5. Expand SSH key path
            let ssh_key_expanded = expand_tilde(&ssh_key);
            if !ssh_key_expanded.exists() {
                return Err(anyhow!("SSH key not found: {}", ssh_key_expanded.display()));
            }
            
            // 6. Generate transfer ID
            let transfer_id = uuid::Uuid::new_v4();
            let remote_base = format!("/home/{}/dnassf_received/incoming/.part/{}", user, transfer_id);
            
            println!("\n📡 Connecting to {}@{}:{}...", user, host, ssh_port);
            
            // 7. Connect and upload
            let mut ssh = ssh_transfer::SshTransfer::connect(&host, ssh_port, &user, &ssh_key_expanded)?;
            println!("✓ Connected");
            
            ssh.exec(&format!("mkdir -p {}", remote_base))?;
            
            println!("\n📤 Uploading files...");
            let file_name = file_path.file_name().unwrap().to_string_lossy();
            ssh.upload_file(&file_path, &format!("{}/{}", remote_base, file_name))?;
            println!("  ✓ {}", file_name);
            
            let key_name = key_path.file_name().unwrap().to_string_lossy();
            ssh.upload_file(&key_path, &format!("{}/{}", remote_base, key_name))?;
            println!("  ✓ {}", key_name);
            
            let manifest_name = manifest_path.file_name().unwrap().to_string_lossy();
            ssh.upload_file(&manifest_path, &format!("{}/{}", remote_base, manifest_name))?;
            println!("  ✓ {}", manifest_name);
            
            // 8. Atomic move to ready
            let ready_dir = format!("/home/{}/dnassf_received/incoming/ready/{}", user, transfer_id);
            ssh.exec(&format!("mkdir -p /home/{}/dnassf_received/incoming/ready && mv {} {}", 
                user, remote_base, ready_dir))?;
            
            println!("\n✅ Transfer complete!");
            println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
            println!("📊 Transfer Details:");
            println!("   Transfer ID: {}", transfer_id);
            println!("   Recipient:   {}@{}", user, host);
            println!("   Remote Path: {}", ready_dir);
            println!("   SHA256:      {}...", &manifest.sha256[..16]);
            println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
            
            fs::remove_file(manifest_path).ok();
        }
        
        Cmd::ListDatabank { filter, detailed } => {
            println!("📚 Databank Files\n");
            
            let db_path = PathBuf::from("databank/dnassf.db");
            if !db_path.exists() {
                println!("⚠️  Databank is empty");
                return Ok(());
            }
            
            let conn = Connection::open(&db_path)?;
            
            let query = if let Some(ref f) = filter {
                format!("SELECT id, file_id, path, created_at, base_count FROM files 
                        WHERE file_id LIKE '%{}%' OR path LIKE '%{}%' 
                        ORDER BY created_at DESC", f, f)
            } else {
                "SELECT id, file_id, path, created_at, base_count FROM files 
                 ORDER BY created_at DESC".to_string()
            };
            
            let mut stmt = conn.prepare(&query)?;
            let rows = stmt.query_map([], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, i64>(4)?,
                ))
            })?;
            
            let mut count = 0;
            for row in rows {
                let (id, file_id, path, created_at, base_count) = row?;
                count += 1;
                
                if detailed {
                    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
                    println!("ID:       {}", id);
                    println!("File ID:  {}", file_id);
                    println!("Path:     {}", path);
                    println!("Created:  {}", created_at);
                    println!("Bases:    {}", base_count);
                } else {
                    println!("{:4} | {} | {}", id, file_id, path);
                }
            }
            
            if count == 0 {
                println!("⚠️  No files found");
            } else {
                println!("\n📊 Total: {} file(s)", count);
            }
        }
    }
    Ok(())
}

// Helper function to build KeySource from CLI args
fn build_key_source(
    x25519_secret: Option<&str>,
    unwrap_url: Option<String>,
    mtls_cert: Option<PathBuf>,
    mtls_key: Option<PathBuf>,
    ca_cert: Option<PathBuf>,
) -> Result<KeySource<'static>> {
    if let Some(hexsk) = x25519_secret {
        let sk_vec = hex::decode(hexsk)?;
        let sk: [u8; 32] = sk_vec.as_slice().try_into()
            .map_err(|_| anyhow::anyhow!("Invalid X25519 secret key length"))?;
        // Leak to get 'static lifetime (acceptable for CLI)
        let sk_static: &'static [u8; 32] = Box::leak(Box::new(sk));
        Ok(KeySource::X25519Secret(sk_static))
    } else if let (Some(url), Some(cert), Some(key), Some(ca)) = (unwrap_url, mtls_cert, mtls_key, ca_cert) {
        let cc = fs::read(cert)?;
        let ck = fs::read(key)?;
        let ca = fs::read(ca)?;
        Ok(KeySource::RemoteService {
            url,
            mtls_client_cert: cc,
            mtls_client_key: ck,
            ca_cert: ca,
        })
    } else {
        anyhow::bail!("Provide either --x25519-secret or --unwrap-url with --mtls-cert/--mtls-key/--ca-cert")
    }
}

fn fingerprint_x25519(pubkey: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let h = Sha256::digest(pubkey);
    use base64::{Engine as _, engine::general_purpose};
    let b64 = general_purpose::STANDARD.encode(h);
    format!("x25519 SHA256:{}", b64)
}

fn fasta_extract_bases(text: &str) -> (Vec<u8>, bool) {
    let mut out = Vec::with_capacity(text.len());
    let mut has_u = false;
    for line in text.lines() {
        if line.starts_with('>') { continue; }
        for b in line.bytes() {
            match b {
                b'A'|b'a'|b'C'|b'c'|b'G'|b'g'|b'T'|b't' => out.push(b.to_ascii_uppercase()),
                b'U'|b'u' => { has_u = true; out.push(b'T'); }
                _ => {},
            }
        }
    }
    (out, has_u)
}

fn print_dnassf_summary(file: &[u8], fp: &str) {
    use bytes::{Buf};
    let mut rd = std::io::Cursor::new(file);
    let mut magic = [0u8;8]; let _ = rd.copy_to_slice(&mut magic);
    let flags = rd.get_u8();
    let mode = rd.get_u8();
    let sym = rd.get_u8();
    let _res = rd.get_u8();
    let hl = rd.get_u32_le() as usize;
    let hdr_off = 16usize;
    let iv_off = 16 + hl;
    let mut skip = vec![0u8; hl]; let _= rd.copy_to_slice(&mut skip);
    let mut iv = [0u8;12]; let _ = rd.copy_to_slice(&mut iv);
    let wk_len = rd.get_u32_le() as usize; let wk_off = (iv_off + 12) + 4;
    let mut wk = vec![0u8; wk_len]; let _ = rd.copy_to_slice(&mut wk);
    let cl = rd.get_u64_le() as usize; let ct_off = wk_off + wk_len + 8;
    println!("DNASSF summary:\n magic={} flags=0x{:02x} mode={} sym={}\n header_len={} header_off=16\n iv_off={} wrapped_len={} wrapped_off={}\n ciphertext_len={} ciphertext_off={}\n fingerprint={}",
        String::from_utf8_lossy(&magic), flags, mode, sym, hl, iv_off, wk_len, wk_off, cl, ct_off, fp);
}

#[derive(Copy, Clone)]
enum FileFmt { Fasta, Fastq, Genbank }

fn detect_format(text: &str) -> FileFmt {
    // Simple detection: FASTA starts with >, FASTQ starts with @ and has + line, GenBank has LOCUS/ORIGIN
    if text.trim_start().starts_with('>') { return FileFmt::Fasta; }
    if text.contains("\n+") && text.trim_start().starts_with('@') { return FileFmt::Fastq; }
    FileFmt::Genbank
}

fn fastq_extract_bases(text: &str) -> Result<(Vec<u8>, bool)> {
    // FASTQ records: @id, sequence, +, quality
    let mut lines = text.lines();
    let mut out = Vec::new();
    let mut has_u = false;
    loop {
        let Some(h) = lines.next() else { break };
        if !h.starts_with('@') { anyhow::bail!("invalid FASTQ: header must start with @"); }
        let Some(seq) = lines.next() else { break };
        let Some(plus) = lines.next() else { break };
        if !plus.starts_with('+') { anyhow::bail!("invalid FASTQ: missing + line"); }
        let Some(qual) = lines.next() else { break };
        if qual.len() != seq.len() { anyhow::bail!("invalid FASTQ: quality length mismatch"); }
        for b in seq.bytes() {
            match b { 
                b'A'|b'a'|b'C'|b'c'|b'G'|b'g'|b'T'|b't' => out.push(b.to_ascii_uppercase()),
                b'U'|b'u' => { has_u = true; out.push(b'T'); }
                _ => {} 
            }
        }
    }
    Ok((out, has_u))
}

fn genbank_extract_bases(text: &str) -> (Vec<u8>, bool) {
    let mut in_origin = false;
    let mut out = Vec::new();
    let mut has_u = false;
    for line in text.lines() {
        if line.starts_with("ORIGIN") { in_origin = true; continue; }
        if in_origin {
            if line.starts_with("//") { break; }
            for b in line.bytes() {
                match b { 
                    b'A'|b'a'|b'C'|b'c'|b'G'|b'g'|b'T'|b't' => out.push(b.to_ascii_uppercase()),
                    b'U'|b'u' => { has_u = true; out.push(b'T'); }
                    _ => {} 
                }
            }
        }
    }
    (out, has_u)
}

fn select_or_generate_recipient(recipient_x25519_pub: Option<String>) -> Result<(Vec<u8>, String, Option<String>)> {
    if let Some(hexpub) = recipient_x25519_pub {
        let b = hex::decode(hexpub).map_err(|e| anyhow::anyhow!(e))?;
        let fp = fingerprint_x25519(&b);
        Ok((b, fp, None))
    } else {
        let sk = x25519_dalek::StaticSecret::random_from_rng(rand::rngs::OsRng);
        let pk = x25519_dalek::PublicKey::from(&sk);
        let fp = fingerprint_x25519(pk.as_bytes());
        eprintln!("⚠️  WARNING: Secret key displayed only once!");
        eprintln!("⚠️  Save immediately - cannot be recovered!");
        eprintln!("[demo] generated recipient X25519 keypair:");
        eprintln!("  pub: {}", hex::encode(pk.as_bytes()));
        eprintln!("  sec: {}", hex::encode(sk.as_bytes()));
        eprintln!("  fp:  {}", fp);
        eprintln!("\n🔒 Store securely in a password manager or wrap it.");
        Ok((pk.as_bytes().to_vec(), fp, Some(hex::encode(sk.as_bytes()))))
    }
}

fn decrypt_and_read_header(file: &[u8], source: KeySource) -> Result<(Vec<u8>, HeaderV1)> {
    // Parse header JSON first
    use bytes::Buf;
    let mut rd = std::io::Cursor::new(file);
    let mut magic = [0u8;8]; let _ = rd.copy_to_slice(&mut magic);
    let _flags = rd.get_u8(); let _mode = rd.get_u8(); let _sym = rd.get_u8(); let _res = rd.get_u8();
    let hl = rd.get_u32_le() as usize;
    let mut hdr = vec![0u8; hl]; let _ = rd.copy_to_slice(&mut hdr);
    let header: HeaderV1 = serde_json::from_slice(&hdr)?;
    let pt = open_dnassf(file, source)?;
    Ok((pt, header))
}

fn verify_sha512(bases: &[u8], notes: Option<&str>) {
    if let Some(n) = notes {
        if let Some(hexhash) = n.strip_prefix("sha512:") {
            let h = Sha512::digest(bases);
            let ok = hex::encode(h) == hexhash;
            eprintln!("integrity (sha512) match: {}", if ok { "true" } else { "false" });
        }
    }
}

fn opt_hex32_to_arr(opt: Option<&str>) -> Result<Option<[u8;32]>> {
    if let Some(s) = opt {
        let v = hex::decode(s)?;
        let arr: [u8;32] = v.as_slice().try_into().map_err(|_| anyhow::anyhow!("bad key size"))?;
        Ok(Some(arr))
    } else { Ok(None) }
}

fn print_header_only(file: &[u8]) -> Result<()> {
    use bytes::Buf;
    let mut rd = std::io::Cursor::new(file);
    let mut magic = [0u8;8]; let _ = rd.copy_to_slice(&mut magic);
    let flags = rd.get_u8();
    let mode = rd.get_u8();
    let sym = rd.get_u8();
    let _res = rd.get_u8();
    let hl = rd.get_u32_le() as usize;
    let mut hdr = vec![0u8; hl]; let _ = rd.copy_to_slice(&mut hdr);
    let header: HeaderV1 = serde_json::from_slice(&hdr)?;
    println!("inspect:\n magic={} flags=0x{:02x} mode={} sym={}\n header_len={}\n file_id={} created_at={} uploader={}\n key_fp={} dna_encoding={} dna_length={} notes={}",
        String::from_utf8_lossy(&magic), flags, mode, sym, hl,
        header.file_id, header.created_at, header.uploader,
        header.key_fingerprint, header.dna_encoding, header.dna_length, header.notes.unwrap_or_default());
    Ok(())
}

fn init_db(conn: &mut Connection) -> Result<()> {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS files(
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            file_id TEXT NOT NULL,
            path TEXT NOT NULL,
            key_fp TEXT NOT NULL,
            file_hash TEXT NOT NULL,
            created_at TEXT NOT NULL,
            base_count INTEGER
        )",
        [],
    )?;
    // Add base_count column if it doesn't exist (migration)
    conn.execute(
        "ALTER TABLE files ADD COLUMN base_count INTEGER",
        [],
    ).ok(); // Ignore error if column already exists
    Ok(())
}

fn smart_extract_bases(text: &str) -> Result<Vec<u8>> {
    // Try to detect format and extract bases intelligently
    let text = text.trim();
    
    // Check if it's a file format (FASTA, FASTQ, GenBank)
    let (bases, has_u) = if text.starts_with('>') || text.contains("\n>") {
        // FASTA
        Ok(fasta_extract_bases(text))
    } else if text.starts_with('@') && text.contains("\n+") {
        // FASTQ
        fastq_extract_bases(text)
    } else if text.contains("LOCUS") || text.contains("ORIGIN") {
        // GenBank
        Ok(genbank_extract_bases(text))
    } else {
        // Otherwise treat as raw sequence (filter out non-ACGTU)
        let mut bases = Vec::new();
        let mut has_u = false;
        
        for b in text.bytes() {
            match b {
                b'A'|b'a' => bases.push(b'A'),
                b'C'|b'c' => bases.push(b'C'),
                b'G'|b'g' => bases.push(b'G'),
                b'T'|b't' => bases.push(b'T'),
                b'U'|b'u' => {
                    has_u = true;
                    bases.push(b'T'); // Convert U to T for storage
                }
                _ => {} // Skip whitespace, numbers, etc.
            }
        }
        Ok((bases, has_u))
    }?;
    
    if has_u {
        println!("ℹ️  Detected RNA sequence (U→T conversion for storage)");
    }
    
    Ok(bases)
}

/// Smart file reading with automatic encoding detection
fn read_file_smart(path: &Path) -> Result<String> {
    // Try UTF-8 first (most common)
    if let Ok(content) = fs::read_to_string(path) {
        return Ok(content);
    }
    
    // Read as bytes for other encodings
    let bytes = fs::read(path)?;
    
    // Check for UTF-16 LE BOM (0xFF 0xFE)
    if bytes.len() >= 2 && bytes[0] == 0xFF && bytes[1] == 0xFE {
        return decode_utf16_le(&bytes[2..]);
    }
    
    // Check for UTF-16 BE BOM (0xFE 0xFF)
    if bytes.len() >= 2 && bytes[0] == 0xFE && bytes[1] == 0xFF {
        return decode_utf16_be(&bytes[2..]);
    }
    
    // Try to detect UTF-16 LE without BOM (common in Windows)
    if bytes.len() >= 4 && bytes.len() % 2 == 0 {
        // Check if it looks like UTF-16 LE (many null bytes in odd positions)
        let null_count: usize = bytes.iter().skip(1).step_by(2).filter(|&&b| b == 0).count();
        if null_count > bytes.len() / 4 {
            return decode_utf16_le(&bytes);
        }
    }
    
    // Fallback: lossy UTF-8 conversion
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

/// Decode UTF-16 LE bytes to String
fn decode_utf16_le(bytes: &[u8]) -> Result<String> {
    let u16_vec: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]]))
        .collect();
    
    String::from_utf16(&u16_vec)
        .map_err(|e| anyhow!("UTF-16 LE decode error: {}", e))
}

/// Decode UTF-16 BE bytes to String
fn decode_utf16_be(bytes: &[u8]) -> Result<String> {
    let u16_vec: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|chunk| u16::from_be_bytes([chunk[0], chunk[1]]))
        .collect();
    
    String::from_utf16(&u16_vec)
        .map_err(|e| anyhow!("UTF-16 BE decode error: {}", e))
}

fn sanitize_filename(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' || c == '.' { c } else { '_' })
        .collect()
}

fn truncate(s: &str, max_len: usize) -> String {
    if s.len() <= max_len {
        s.to_string()
    } else {
        format!("{}...", &s[..max_len-3])
    }
}

struct HeaderInfo {
    file_id: String,
    key_fp: String,
    dna_length: u64,
    uploader: String,
}

fn extract_header_info(file: &[u8]) -> Result<HeaderInfo> {
    use bytes::Buf;
    let mut rd = std::io::Cursor::new(file);
    let mut magic = [0u8;8]; let _ = rd.copy_to_slice(&mut magic);
    if &magic != b"DNASSF10" {
        anyhow::bail!("Invalid DNASSF file");
    }
    let _flags = rd.get_u8(); let _mode = rd.get_u8(); let _sym = rd.get_u8(); let _res = rd.get_u8();
    let hl = rd.get_u32_le() as usize;
    let mut hdr = vec![0u8; hl]; let _ = rd.copy_to_slice(&mut hdr);
    let header: HeaderV1 = serde_json::from_slice(&hdr)?;
    Ok(HeaderInfo {
        file_id: header.file_id,
        key_fp: header.key_fingerprint,
        dna_length: header.dna_length,
        uploader: header.uploader,
    })
}

// ============================================================================
// UNWRAPPER SERVICE (Integrated for single binary)
// ============================================================================

use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use axum::{routing::post, Router, Json};
use serde::{Deserialize, Serialize as SerdeSerialize};

#[derive(Deserialize)]
struct UnwrapReq {
    mode: u8,
    header_hash_b64: String,
    wrapped_b64: String,
    key_fingerprint: String,
}

#[derive(SerdeSerialize)]
struct UnwrapResp {
    ok: bool,
    sym_key_b64: Option<String>,
    error_code: Option<String>,
}

#[derive(Clone)]
struct KeyStore {
    keys: Arc<RwLock<HashMap<String, [u8; 32]>>>,
}

impl KeyStore {
    fn load_from_dir(dir: PathBuf) -> Result<Self> {
        let mut keys = HashMap::new();
        if dir.exists() {
            for entry in fs::read_dir(&dir)? {
                let entry = entry?;
                let path = entry.path();
                if path.is_file() {
                    let fp = path.file_name().unwrap().to_string_lossy().to_string();
                    let content = fs::read_to_string(&path)?;
                    let hex = content.trim();
                    if let Ok(bytes) = hex::decode(hex) {
                        if bytes.len() == 32 {
                            let mut arr = [0u8; 32];
                            arr.copy_from_slice(&bytes);
                            keys.insert(fp.clone(), arr);
                            tracing::info!("Loaded key: {}", fp);
                        }
                    }
                }
            }
        }
        Ok(Self { keys: Arc::new(RwLock::new(keys)) })
    }

    fn get_x25519_secret(&self, fp: &str) -> Option<[u8; 32]> {
        self.keys.read().ok()?.get(fp).copied()
    }

    fn allow(&self, _fp: &str) -> bool {
        // Rate limiting can be added here
        true
    }
}

async fn serve_unwrapper(
    _tls_cert: PathBuf,
    _tls_key: PathBuf,
    _client_ca: PathBuf,
    _keys_dir: PathBuf,
    _bind: String,
) -> Result<()> {
    eprintln!("ERROR: The embedded unwrapper service has been removed.");
    eprintln!("Please use the standalone 'dnassf-unwrapper' binary instead:");
    eprintln!("  cd services/dnassf-unwrapper");
    eprintln!("  cargo run --release");
    eprintln!();
    eprintln!("Set environment variables:");
    eprintln!("  DNASSF_TLS_CERT=server.pem");
    eprintln!("  DNASSF_TLS_KEY=server.key");
    eprintln!("  DNASSF_CLIENT_CA=client-ca.pem");
    eprintln!("  DNASSF_X25519_KEYS=./keys");
    anyhow::bail!("Use standalone dnassf-unwrapper service")
}

async fn handle_unwrap(store: KeyStore, req: UnwrapReq) -> UnwrapResp {
    if req.mode != KeyWrapMode::X25519Seal as u8 {
        return UnwrapResp {
            ok: false,
            sym_key_b64: None,
            error_code: Some("ERR_UNSUPPORTED_WRAP".into()),
        };
    }
    if !store.allow(&req.key_fingerprint) {
        return fail_unwrap("ERR_RATE_LIMIT");
    }
    use base64::{Engine as _, engine::general_purpose};
    let header_hash = match general_purpose::STANDARD.decode(&req.header_hash_b64) {
        Ok(b) => b,
        Err(_) => return fail_unwrap("ERR_INVALID_FORMAT"),
    };
    let wrapped = match general_purpose::STANDARD.decode(&req.wrapped_b64) {
        Ok(b) => b,
        Err(_) => return fail_unwrap("ERR_INVALID_FORMAT"),
    };
    match store.get_x25519_secret(&req.key_fingerprint) {
        Some(sk) => match dnassf::wrap::x25519::unwrap_x25519(&sk, &wrapped, &header_hash) {
            Ok(k) => UnwrapResp {
                ok: true,
                sym_key_b64: Some(general_purpose::STANDARD.encode(k)),
                error_code: None,
            },
            Err(_) => fail_unwrap("ERR_UNWRAP_FAILED"),
        },
        None => fail_unwrap("ERR_KEY_NOT_FOUND"),
    }
}

fn fail_unwrap(code: &str) -> UnwrapResp {
    UnwrapResp {
        ok: false,
        sym_key_b64: None,
        error_code: Some(code.into()),
    }
}


