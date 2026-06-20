"""
BIOCRYPT_Final.pptx upgrade:
1. Slide 19 (Module 5-7: format/wrap/cli) — add CLI SSH sharing sidebar
2. Slide 22 (Performance) — update with exact PDF benchmark numbers  
3. All module slides — fix Rust module paths per PDF Table 3.4
Uses original white template colours exactly.
"""
from pptx import Presentation
from pptx.util import Inches, Pt
from pptx.dml.color import RGBColor
from pptx.enum.text import PP_ALIGN
from pptx.oxml.ns import qn
from lxml import etree
from copy import deepcopy

SRC = r'x:/BioPiracy/BIOCRYPT_Final.pptx'
DST = r'x:/BioPiracy/BIOCRYPT_v2.pptx'

prs = Presentation(SRC)
W, H = prs.slide_width, prs.slide_height

# ── Template colours ────────────────────────────────────────────────
C_TITLE  = RGBColor(0x70, 0x30, 0xA0)
C_HEAD   = RGBColor(0x00, 0x33, 0x66)
C_BODY   = RGBColor(0x11, 0x11, 0x11)
C_WHITE  = RGBColor(0xFF, 0xFF, 0xFF)
C_GREEN  = RGBColor(0x00, 0x60, 0x00)
C_YELLOW = RGBColor(0x60, 0x40, 0x00)

# Sidebar box fill colours
SB_BG    = RGBColor(0x1A, 0x1A, 0x2E)   # dark navy for code block
SB_HEAD  = RGBColor(0x16, 0x21, 0x3E)   # header band
SB_LINE  = RGBColor(0x00, 0xD4, 0xFF)   # cyan accent line
SB_CMD   = RGBColor(0x00, 0xFF, 0x9F)   # command green
SB_ARG   = RGBColor(0xCC, 0xCC, 0xFF)   # arg light purple
SB_CMT   = RGBColor(0x88, 0x88, 0x88)   # comment grey

FONT     = "Calibri"
MONO     = "Courier New"

# ── Helpers ─────────────────────────────────────────────────────────
def clear_tf(tf):
    txBody = tf._txBody
    for p in txBody.findall(qn('a:p')): txBody.remove(p)
    etree.SubElement(txBody, qn('a:p'))

def tb(slide, x, y, w, h):
    return slide.shapes.add_textbox(x, y, w, h)

def add_rect(slide, x, y, w, h, fill, border=None, bw=Pt(1)):
    sh = slide.shapes.add_shape(1, x, y, w, h)
    sh.fill.solid(); sh.fill.fore_color.rgb = fill
    if border: sh.line.color.rgb = border; sh.line.width = bw
    else: sh.line.fill.background()
    return sh

def para(tf, text, fs=9, fc=C_BODY, bold=False, italic=False,
         font=FONT, align=PP_ALIGN.LEFT, first=False):
    if first:
        p = tf.paragraphs[0]
    else:
        p = tf.add_paragraph()
    p.alignment = align
    r = p.add_run()
    r.text = text
    r.font.size = Pt(fs)
    r.font.bold = bold
    r.font.italic = italic
    r.font.color.rgb = fc
    r.font.name = font
    return p

def label(slide, x, y, w, h, text, fs=9, fc=C_BODY, bold=False,
          align=PP_ALIGN.LEFT, font=FONT, wrap=True):
    shape = tb(slide, x, y, w, h)
    tf = shape.text_frame
    tf.word_wrap = wrap
    para(tf, text, fs=fs, fc=fc, bold=bold, align=align, font=font, first=True)
    return shape

def remove_content_textboxes(slide):
    """Remove only non-placeholder textboxes (content shapes)."""
    to_del = [sh for sh in slide.shapes
              if sh.shape_type == 17 and not sh.is_placeholder]
    for sh in to_del:
        sh._element.getparent().remove(sh._element)

# ════════════════════════════════════════════════════════════════════
# UPGRADE 1 — Slide 19: Module 5-7 + SSH CLI sidebar
# ════════════════════════════════════════════════════════════════════
def upgrade_slide_19(slide):
    """
    Shrink the main content to 60% width, add a CLI command
    sidebar on the right covering SSH Sharing & all key commands.
    Module paths corrected per PDF Table 3.4.
    """
    remove_content_textboxes(slide)

    # ── MAIN CONTENT (left 5.8") ──────────────────────────────────
    main_tb = slide.shapes.add_textbox(
        Inches(0.20), Inches(0.98), Inches(5.60), Inches(6.0))
    tf = main_tb.text_frame; tf.word_wrap = True

    para(tf, "Module 5: format.rs  →  dna/format.rs",
         fs=13.5, fc=C_TITLE, bold=True, first=True)
    para(tf, "Purpose", fs=11, fc=C_HEAD, bold=True)
    para(tf, "Parses file magic bytes and biological headers to auto-detect FASTA, FASTQ, GenBank. "
             "Produces FormatInfo struct passed as AAD to AES-GCM — cryptographically binding "
             "format context to every ciphertext.", fs=9.5, fc=C_BODY)
    para(tf, "Key Functions", fs=11, fc=C_HEAD, bold=True)
    for fn in ["detect_format(bytes) → FileFormat {FASTA|FASTQ|GenBank|Raw}",
               "detect_encoding(bytes) → Encoding {UTF8|UTF16LE|UTF16BE|ASCII}",
               "detect_sequence_type(seq) → SeqType {DNA|RNA|Ambiguous}",
               "build_aad(fmt_info) → Vec<u8>  (bound as AAD in GCM)"]:
        para(tf, f"  ▸ {fn}", fs=8.5, fc=C_BODY, font=MONO)
    para(tf, "")

    para(tf, "Module 6: wrap.rs  →  crypto/aead.rs (Age wrapper)",
         fs=13.5, fc=C_TITLE, bold=True)
    para(tf, "Purpose", fs=11, fc=C_HEAD, bold=True)
    para(tf, "Age encryption wraps session keys to multiple X25519 recipient public keys → .key.age. "
             "Safe to share over email/cloud. No master key exposed; recipients decrypt independently.",
         fs=9.5, fc=C_BODY)
    para(tf, "Key Functions", fs=11, fc=C_HEAD, bold=True)
    for fn in ["wrap_key(session_key, [pubkeys]) → .key.age file",
               "unwrap_key(age_file, private_key) → session_key",
               "add_recipient(age_file, new_pubkey) → updated .key.age"]:
        para(tf, f"  ▸ {fn}", fs=8.5, fc=C_BODY, font=MONO)
    para(tf, "")

    para(tf, "Module 7: cli.rs / db/databank.rs",
         fs=13.5, fc=C_TITLE, bold=True)
    para(tf, "cli.rs — Command routing via clap; db/databank.rs — SQLite metadata (NEVER stores sequences).",
         fs=9.5, fc=C_BODY)
    para(tf, "Schema: id | filename | format | encoding | compressed | nonce | key_hash | timestamp",
         fs=8.5, fc=C_HEAD, font=MONO)

    # ── SIDEBAR: CLI COMMANDS (right 3.9") ─────────────────────────
    sx = Inches(6.0)
    sw = Inches(3.78)
    sy = Inches(0.75)
    sh_h = Inches(6.45)

    # Outer dark box
    add_rect(slide, sx, sy, sw, sh_h, SB_BG, SB_LINE, Pt(1.5))

    # Header band
    add_rect(slide, sx, sy, sw, Inches(0.42), SB_HEAD)
    label(slide, sx + Inches(0.1), sy + Inches(0.06), sw - Inches(0.15), Inches(0.32),
          "  CLI COMMAND REFERENCE", fs=9, fc=SB_LINE, bold=True, font=MONO)

    cy = sy + Inches(0.5)

    def cmd_section(title, commands_and_comments):
        nonlocal cy
        # Section header
        add_rect(slide, sx + Inches(0.05), cy, sw - Inches(0.1), Inches(0.26),
                 RGBColor(0x22, 0x22, 0x44))
        label(slide, sx + Inches(0.1), cy + Inches(0.03), sw - Inches(0.15), Inches(0.22),
              title, fs=8, fc=SB_ARG, bold=True, font=MONO)
        cy += Inches(0.3)
        for line, is_cmd, is_comment in commands_and_comments:
            fc = SB_CMD if is_cmd else (SB_CMT if is_comment else C_WHITE)
            label(slide, sx + Inches(0.1), cy, sw - Inches(0.15), Inches(0.24),
                  line, fs=7.5, fc=fc, font=MONO, wrap=False)
            cy += Inches(0.22)
        cy += Inches(0.08)

    cmd_section("# ENCRYPT", [
        ("dnassf-cli encrypt-auto \\", True, False),
        ("  -i sample.fasta \\",        True, False),
        ("  --compress --dna2bit \\",   True, False),
        ("  --recipient-age-pub KEY",   True, False),
        ("# Output: .dnassf + .key.age",False, True),
    ])

    cmd_section("# DECRYPT", [
        ("dnassf-cli decrypt \\",       True, False),
        ("  -i sample.dnassf \\",       True, False),
        ("  -o out.fasta \\",           True, False),
        ("  --x25519-secret <64-hex>",  True, False),
    ])

    cmd_section("# SSH SHARING", [
        ("dnassf-cli share \\",         True, False),
        ("  --input encrypted.dnassf \\",True, False),
        ("  --host user@server.com \\",  True, False),
        ("  --remote-path /data/  \\",   True, False),
        ("  --recipient-age-pub KEY",    True, False),
        ("# .dnassf + .key.age sent",    False, True),
        ("# over SSH/SCP securely",      False, True),
    ])

    cmd_section("# SSH TUNNEL", [
        ("dnassf-cli ssh-tunnel \\",    True, False),
        ("  --host user@server.com \\", True, False),
        ("  --local-port  8080 \\",     True, False),
        ("  --remote-port 443",         True, False),
    ])

    cmd_section("# WORKSPACE", [
        ("dnassf-cli workspace create \\", True, False),
        ("  -o lab.workspace --name Lab",  True, False),
        ("dnassf-cli workspace add-seq \\", True, False),
        ("  -w lab.workspace -i seq.fasta", True, False),
        ("dnassf-cli workspace list -w lab", True, False),
    ])

    cmd_section("# DATABANK", [
        ("dnassf-cli list-databank",    True, False),
        ("dnassf-cli inspect -i x.dnassf",True, False),
        ("dnassf-cli verify \\",        True, False),
        ("  -i x.dnassf --key <hex>",   True, False),
    ])

    print("✓ Slide 19 upgraded: Module 5-7 + CLI SSH sidebar")


# ════════════════════════════════════════════════════════════════════
# UPGRADE 2 — Slide 22: Performance — exact PDF table numbers
# ════════════════════════════════════════════════════════════════════
def upgrade_slide_22(slide):
    """Replace performance numbers with exact values from PDF Table 3.1."""
    remove_content_textboxes(slide)

    main_tb = slide.shapes.add_textbox(
        Inches(0.25), Inches(0.95), Inches(9.50), Inches(6.1))
    tf = main_tb.text_frame; tf.word_wrap = True

    # Section A — benchmarks from PDF Table 3.1
    para(tf, "Performance Evaluation — Benchmark Results",
         fs=15, fc=C_TITLE, bold=True, first=True)
    para(tf, "Source: PDF Table 3.1 — Intel i7-10700K (8 Cores, 3.8 GHz)",
         fs=9, fc=C_HEAD, italic=True)
    para(tf, "")

    # Benchmark table header
    hdr = f"{'Operation':<30}  {'Throughput':>12}  {'Time for 1 GB':>14}"
    para(tf, hdr, fs=10.5, fc=C_HEAD, bold=True, font=MONO)
    para(tf, "─" * 62, fs=8, fc=C_BODY, font=MONO)

    rows = [
        ("AES-256-GCM Encrypt",  "1.2 GB/s",  "0.83 s"),
        ("AES-256-GCM Decrypt",  "1.3 GB/s",  "0.77 s"),
        ("LZ4 Compression",      "520 MB/s",   "1.92 s"),
        ("LZ4 Decompression",    "1800 MB/s",  "0.56 s"),
        ("X25519 Key Exchange",  "50k ops/s",  "N/A"),
    ]
    for op, tp, tg in rows:
        row = f"{op:<30}  {tp:>12}  {tg:>14}"
        para(tf, row, fs=10.5, fc=C_GREEN, font=MONO)
    para(tf, "─" * 62, fs=8, fc=C_BODY, font=MONO)
    para(tf, "")

    # Section B — class mapping from PDF Table 3.4
    para(tf, "Class Responsibilities — Rust Module Mapping  (PDF Table 3.4)",
         fs=13, fc=C_TITLE, bold=True)
    para(tf, "")
    hdr2 = f"{'Class':<18}  {'Rust Module':<22}  {'Primary Responsibility'}"
    para(tf, hdr2, fs=10, fc=C_HEAD, bold=True, font=MONO)
    para(tf, "─" * 70, fs=8, fc=C_BODY, font=MONO)
    class_rows = [
        ("Encryptor",      "crypto/aead.rs",    "AES-256-GCM encrypt, nonce gen"),
        ("Decryptor",      "crypto/aead.rs",    "AES-256-GCM decrypt, tag verify"),
        ("FormatDetector", "dna/format.rs",     "FASTA/FASTQ/GenBank detect, RNA conv"),
        ("Compressor",     "compress.rs",       "LZ4 compress / decompress"),
        ("Databank",       "db/databank.rs",    "SQLite insert, query, delete"),
    ]
    for cls, mod, resp in class_rows:
        row2 = f"{cls:<18}  {mod:<22}  {resp}"
        para(tf, row2, fs=9.5, fc=C_BODY, font=MONO)
    para(tf, "─" * 70, fs=8, fc=C_BODY, font=MONO)
    para(tf, "")

    # Section C — build artifacts from PDF Table 4.1
    para(tf, "Build Artifacts — Platform Packages  (PDF Table 4.1)",
         fs=13, fc=C_TITLE, bold=True)
    para(tf, "")
    hdr3 = f"{'Platform':<18}  {'Installer':<14}  {'Bundle':>10}  {'WebView Runtime'}"
    para(tf, hdr3, fs=10, fc=C_HEAD, bold=True, font=MONO)
    para(tf, "─" * 65, fs=8, fc=C_BODY, font=MONO)
    build_rows = [
        ("Windows 10/11", ".msi / .exe", "≈7.2 MB", "WebView2"),
        ("macOS 12+",     ".dmg / .app", "≈6.8 MB", "WKWebView"),
        ("Linux (deb)",   ".deb",        "≈5.4 MB", "WebKitGTK"),
        ("Linux (rpm)",   ".rpm",        "≈5.4 MB", "WebKitGTK"),
    ]
    for plat, inst, sz, wv in build_rows:
        row3 = f"{plat:<18}  {inst:<14}  {sz:>10}  {wv}"
        para(tf, row3, fs=9.5, fc=C_YELLOW, font=MONO)
    para(tf, "─" * 65, fs=8, fc=C_BODY, font=MONO)

    print("✓ Slide 22 upgraded: Performance + Class Map + Build Artifacts from PDF")


# ════════════════════════════════════════════════════════════════════
# UPGRADE 3 — Fix module paths in slides 17, 18 per PDF Table 3.4
# ════════════════════════════════════════════════════════════════════
def fix_module_paths():
    """Update Rust module paths in all module description slides to match PDF."""
    replacements = {
        "aead.rs — Cryptographic Core":      "crypto/aead.rs — Cryptographic Core",
        "keyex.rs — Key Exchange":           "crypto/aead.rs (keyex) — Key Exchange",
        "dna.rs — 2-Bit DNA Encoding":       "dna/format.rs + dna.rs — 2-Bit Encoding",
        "compress.rs — LZ4 Compression":     "compress.rs — LZ4 Compression",
        "Module 1: aead.rs":                 "Module 1: crypto/aead.rs",
        "Module 2: keyex.rs":                "Module 2: crypto/aead.rs (keyex)",
        "Module 3: dna.rs":                  "Module 3: dna/format.rs",
        "Module 4: compress.rs":             "Module 4: compress.rs",
        "Module 5: format.rs":               "Module 5: dna/format.rs",
        "db.rs — rusqlite":                  "db/databank.rs — rusqlite",
        "db.rs":                             "db/databank.rs",
    }
    fixed = 0
    for i in [16, 17]:   # slides 17, 18 (0-indexed 16, 17)
        slide = prs.slides[i]
        for sh in slide.shapes:
            if not sh.has_text_frame: continue
            for p in sh.text_frame.paragraphs:
                for r in p.runs:
                    for old, new in replacements.items():
                        if old in r.text:
                            r.text = r.text.replace(old, new)
                            fixed += 1
    print(f"✓ Fixed {fixed} module path strings in slides 17-18")


# ════════════════════════════════════════════════════════════════════
# Run all upgrades
# ════════════════════════════════════════════════════════════════════
upgrade_slide_19(prs.slides[18])   # slide 19 = index 18
upgrade_slide_22(prs.slides[21])   # slide 22 = index 21
fix_module_paths()

prs.save(DST)
print(f"\n✅ Saved: {DST}  ({len(prs.slides)} slides)")
