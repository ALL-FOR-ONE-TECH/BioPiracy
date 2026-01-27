# BIOCRYPT Paper - Architecture Diagrams Reference

This document describes all the architecture diagrams included in the BIOCRYPT IEEE paper.

## Diagram Overview

The paper includes **7 comprehensive TikZ diagrams** that visualize the complete DNASSF system architecture:

---

## Figure 1: Five-Layer Architecture

**Location**: Section III-A (System Architecture → Overview)

**Description**: Shows the five distinct layers of the DNASSF framework:

```
┌─────────────────────────┐
│   Input Layer           │ ← Format & Encoding Detection
├─────────────────────────┤
│   Processing Layer      │ ← 2-bit + LZ4 Compression
├─────────────────────────┤
│   Encryption Layer      │ ← AES-256-GCM
├─────────────────────────┤
│   Key Management Layer  │ ← X25519 + Age Wrapping
├─────────────────────────┤
│   Storage Layer         │ ← Dual Databank
└─────────────────────────┘
```

**Features**:
- Color-coded layers (blue, green, purple, yellow, red)
- Vertical flow with arrows
- Side annotations explaining each layer's function

**Purpose**: Provides high-level overview of system architecture

---

## Figure 2: Complete Encryption Workflow (Full-Width)

**Location**: Section III-B (Complete System Workflow)

**Description**: Comprehensive flowchart showing the entire encryption process from input to storage.

**Components**:
- **Input**: DNA File (FASTA/FASTQ)
- **Decision Nodes**: Format Detection, RNA Detection, Key Wrapping
- **Process Nodes**: Encoding Detection, U→T Conversion, Compression, KeyGen, AES-GCM, Age Wrapping
- **Output**: .dnassf file, .key.age file, Databank storage

**Flow**:
1. Input DNA file
2. Format detection (FASTA/FASTQ/GenBank)
3. Encoding detection (UTF-8/16/ASCII)
4. RNA check → U→T conversion if needed
5. 2-bit + LZ4 compression
6. X25519 key generation
7. AES-256-GCM encryption
8. Optional Age key wrapping
9. Storage in databank

**Purpose**: Shows complete data flow through the system

---

## Figure 3: Cryptographic Key Derivation Process

**Location**: Section III-C (Cryptographic Design)

**Description**: Detailed visualization of the cryptographic operations.

**Process Flow**:
```
Alice SK + Bob PK
      ↓
   X25519 ECDH
      ↓
  Shared Secret
      ↓
  HKDF-SHA256
      ↓
  AES-256 Key
      ↓
  AES-256-GCM ← DNA Plaintext + Metadata AAD
      ↓
Ciphertext + Tag
```

**Components**:
- X25519 key exchange
- HKDF key derivation
- AES-GCM authenticated encryption
- Metadata as AAD (Additional Authenticated Data)

**Purpose**: Explains cryptographic key establishment and encryption

---

## Figure 4: DNASSF File Format Structure

**Location**: Section III-D (File Format Specification)

**Description**: Byte-level structure of the .dnassf file format.

**Structure** (top to bottom):
1. **Magic Number** (4 bytes): "DNAS"
2. **Version** (2 bytes): 0x0001
3. **Flags** (2 bytes): Compressed | 2bit
4. **X25519 Public Key** (32 bytes)
5. **Nonce/IV** (12 bytes)
6. **Metadata Length** (4 bytes)
7. **Encrypted Metadata** (variable): Original filename, format
8. **Encrypted DNA Data** (variable): Compressed, 2-bit encoded
9. **GCM Authentication Tag** (16 bytes)

**Visual Features**:
- Color-coded sections
- Brace showing authenticated encrypted portion
- Size annotations

**Purpose**: Documents the binary file format specification

---

## Figure 5: Workspace Database Architecture

**Location**: Section III-E (Workspace Management)

**Description**: Shows the encrypted workspace structure.

**Components**:
- **Encrypted Workspace Container** (SQLite database)
  - `workspace_meta` table
  - `sequences` table
  - `tags` table
- **X25519 Keypair** (encryption key)
- **Encrypted Sequences** (AES-GCM encrypted)

**Purpose**: Illustrates multi-sequence workspace organization

---

## Figure 6: Modular Project Architecture

**Location**: Section IV-B (Project Structure)

**Description**: Shows the Rust project module organization.

**Structure**:
```
         ┌─ aead.rs
         ├─ format.rs
         └─ dna.rs
              ↓
      core/dnassf (library)
         ↙        ↘
  dnassf-cli    dnassf-unwrapper
  (CLI app)     (service)
```

**Components**:
- Core library modules (aead, format, dna)
- CLI application
- Unwrapper service

**Purpose**: Shows code organization and dependencies

---

## Figure 7: Performance Benchmarks Chart

**Location**: Section V-C (Performance Analysis)

**Description**: Bar chart showing throughput for different operations.

**Data Visualized**:
- **Encrypt**: 1200 MB/s
- **Decrypt**: 1300 MB/s
- **Compress**: 520 MB/s
- **Decompress**: 1800 MB/s

**Features**:
- Y-axis: Throughput (MB/s)
- X-axis: Operations
- Values displayed on bars
- Professional pgfplots styling

**Purpose**: Visual comparison of performance metrics

---

## TikZ Styling Guide

### Color Scheme
```latex
\definecolor{layer1}{RGB}{52, 152, 219}   % Blue
\definecolor{layer2}{RGB}{46, 204, 113}   % Green
\definecolor{layer3}{RGB}{155, 89, 182}   % Purple
\definecolor{layer4}{RGB}{241, 196, 15}   % Yellow
\definecolor{layer5}{RGB}{231, 76, 60}    % Red
```

### Node Styles
- **box**: Rounded rectangle with shadow
- **layer**: Wide box for architecture layers
- **component**: Smaller box for modules
- **data**: Cylinder shape for data storage
- **process**: Rectangle for processing steps
- **decision**: Diamond for decision points

### Arrow Style
- **arrow**: Thick arrows with stealth tips
- Automatic positioning using TikZ positioning library

---

## Customization Tips

### Changing Colors
Edit the color definitions at the top of the .tex file:
```latex
\definecolor{layer1}{RGB}{R, G, B}
```

### Adjusting Sizes
Modify the `scale` parameter:
```latex
\begin{tikzpicture}[scale=0.85]
```

### Repositioning Elements
Change `node distance`:
```latex
\begin{tikzpicture}[node distance=1cm and 1.5cm]
```

### Text Width
Adjust `text width` in node styles:
```latex
\node[text width=3cm] (node) {Content};
```

---

## Compilation Notes

### Required TikZ Libraries
```latex
\usetikzlibrary{
  shapes.geometric,
  arrows.meta,
  positioning,
  fit,
  backgrounds,
  shadows,
  calc,
  patterns,
  decorations.pathmorphing
}
```

### Performance Chart Requirements
```latex
\usepackage{pgfplots}
\pgfplotsset{compat=1.18}
```

### Compilation Time
- **First compile**: ~45-60 seconds (TikZ rendering)
- **Subsequent**: ~20-30 seconds
- **Overleaf**: Faster cloud compilation

---

## Diagram Quality

All diagrams are:
- ✅ **Vector graphics** (scalable to any size)
- ✅ **Publication quality** (300+ DPI equivalent)
- ✅ **Editable** (pure LaTeX/TikZ code)
- ✅ **Professional styling** (IEEE standards)
- ✅ **Color-coded** (easy to understand)
- ✅ **Well-documented** (clear labels and annotations)

---

## Exporting Individual Diagrams

To export a single diagram as standalone PDF:

```latex
\documentclass{standalone}
\usepackage{tikz}
\usetikzlibrary{...}
% Copy diagram code here
\begin{document}
\begin{tikzpicture}
  % Diagram code
\end{tikzpicture}
\end{document}
```

Then compile with `pdflatex`.

---

## Accessibility

All diagrams include:
- Clear labels
- High contrast colors
- Readable font sizes
- Logical flow direction
- Descriptive captions

---

## References

- **TikZ Manual**: https://tikz.dev/
- **PGFPlots Manual**: http://pgfplots.sourceforge.net/
- **IEEE Graphics Guidelines**: https://www.ieee.org/publications/authors/

---

**Note**: All diagrams are integrated into the main paper and will be automatically numbered and referenced by LaTeX during compilation.
