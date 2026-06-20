"""
BIOCRYPT — Add 7 Diagram Slides (same white template)
Inserts: System Layered, Flowchart, DFD, ER, Use Case, Collaboration, Sequence
"""
from pptx import Presentation
from pptx.util import Inches, Pt
from pptx.dml.color import RGBColor
from pptx.enum.text import PP_ALIGN
from pptx.oxml.ns import qn
from lxml import etree
from copy import deepcopy

SRC = r'x:/BioPiracy/BIOCRYPT_Updated.pptx'
DST = r'x:/BioPiracy/BIOCRYPT_Final.pptx'

prs = Presentation(SRC)
W, H = prs.slide_width, prs.slide_height

# ── Original template colours ─────────────────────────
C_TITLE   = RGBColor(0x70,0x30,0xA0)
C_HEAD    = RGBColor(0x00,0x33,0x66)
C_BODY    = RGBColor(0x11,0x11,0x11)
# Diagram fill colours (light, white-template friendly)
F_BLUE    = RGBColor(0xD0,0xE4,0xF7)
F_GREEN   = RGBColor(0xC8,0xF0,0xDB)
F_YELLOW  = RGBColor(0xFF,0xF0,0xC0)
F_PURPLE  = RGBColor(0xE8,0xD5,0xF5)
F_PINK    = RGBColor(0xF8,0xD7,0xDA)
F_GREY    = RGBColor(0xEE,0xEE,0xEE)
F_TEAL    = RGBColor(0xC8,0xF0,0xF0)
F_WHITE   = RGBColor(0xFF,0xFF,0xFF)
# Border colours
B_BLUE    = RGBColor(0x00,0x70,0xC0)
B_GREEN   = RGBColor(0x00,0x70,0x35)
B_PURPLE  = RGBColor(0x70,0x30,0xA0)
B_DARK    = RGBColor(0x33,0x33,0x33)
B_RED     = RGBColor(0xCC,0x00,0x00)
B_TEAL    = RGBColor(0x00,0x80,0x80)
FONT = "Calibri"

# ═══════════════════════════════════════════
# HELPERS
# ═══════════════════════════════════════════
def clear_tf(tf):
    txBody = tf._txBody
    for p in txBody.findall(qn('a:p')):
        txBody.remove(p)
    etree.SubElement(txBody, qn('a:p'))

def box(slide, x, y, w, h, text="", fill=F_BLUE, border=B_BLUE,
        fs=9, fc=C_BODY, bold=False, shape_type=1):
    sh = slide.shapes.add_shape(shape_type, x, y, w, h)
    sh.fill.solid(); sh.fill.fore_color.rgb = fill
    sh.line.color.rgb = border; sh.line.width = Pt(1.2)
    tf = sh.text_frame; tf.word_wrap = True
    tf.auto_size = None
    p = tf.paragraphs[0]; p.alignment = PP_ALIGN.CENTER
    r = p.add_run(); r.text = text
    r.font.size = Pt(fs); r.font.bold = bold
    r.font.color.rgb = fc; r.font.name = FONT
    return sh

def oval(slide, x, y, w, h, text="", fill=F_GREEN, border=B_GREEN, fs=9, fc=C_BODY, bold=False):
    return box(slide, x, y, w, h, text, fill, border, fs, fc, bold, shape_type=9)

def diamond(slide, x, y, w, h, text="", fill=F_YELLOW, border=B_DARK, fs=8):
    return box(slide, x, y, w, h, text, fill, border, fs, C_BODY, False, shape_type=4)

def label(slide, x, y, w, h, text, fs=8, fc=C_BODY, bold=False, align=PP_ALIGN.LEFT):
    tb = slide.shapes.add_textbox(x, y, w, h)
    tf = tb.text_frame; tf.word_wrap = True
    p = tf.paragraphs[0]; p.alignment = align
    r = p.add_run(); r.text = text
    r.font.size = Pt(fs); r.font.bold = bold
    r.font.color.rgb = fc; r.font.name = FONT
    return tb

def vline(slide, x, y, h, color=B_DARK):
    sh = slide.shapes.add_shape(1, x, y, Pt(1.5), h)
    sh.fill.solid(); sh.fill.fore_color.rgb = color
    sh.line.fill.background(); return sh

def hline(slide, x, y, w, color=B_DARK):
    sh = slide.shapes.add_shape(1, x, y, w, Pt(1.5))
    sh.fill.solid(); sh.fill.fore_color.rgb = color
    sh.line.fill.background(); return sh

def arrow_down(slide, x, y):
    label(slide, x-Inches(0.1), y, Inches(0.2), Inches(0.2), "▼", fs=8, fc=B_DARK)

def arrow_right(slide, x, y):
    label(slide, x, y-Inches(0.08), Inches(0.2), Inches(0.2), "►", fs=8, fc=B_DARK)

def section_bar(slide, text):
    sh = slide.shapes.add_shape(1, Inches(0.15), Inches(0.68), W-Inches(0.3), Inches(0.28))
    sh.fill.solid(); sh.fill.fore_color.rgb = C_TITLE
    sh.line.fill.background()
    label(slide, Inches(0.2), Inches(0.7), W-Inches(0.4), Inches(0.24),
          text, fs=9, fc=F_WHITE, bold=True)

# ═══════════════════════════════════════════
# SLIDE FACTORY — duplicate template slide
# ═══════════════════════════════════════════
def make_slide(prs, title_text, insert_at, template_idx=11):
    """Clone template slide, clear content, set title, insert at position."""
    tpl = prs.slides[template_idx]
    layout = tpl.slide_layout
    new_slide = prs.slides.add_slide(layout)

    # Copy placeholder shapes from template
    dst = new_slide.shapes._spTree
    for sh in tpl.shapes:
        if sh.is_placeholder:
            dst.append(deepcopy(sh._element))

    # Set the title placeholder
    for sh in new_slide.shapes:
        if sh.is_placeholder and sh.has_text_frame and sh.top < Inches(1.0):
            tf = sh.text_frame; clear_tf(tf)
            p = tf.paragraphs[0]
            r = p.add_run(); r.text = title_text
            r.font.size = Pt(34); r.font.bold = True
            r.font.color.rgb = C_TITLE; r.font.name = "Times New Roman"
            break

    # Move to correct position
    sldIdLst = prs.slides._sldIdLst
    last = sldIdLst[-1]
    sldIdLst.remove(last)
    sldIdLst.insert(insert_at, last)
    return prs.slides[insert_at]

# ═══════════════════════════════════════════
# DIAGRAM 1 — SYSTEM LAYERED ARCHITECTURE
# ═══════════════════════════════════════════
def draw_layered(slide):
    section_bar(slide, "Five-Layer Architecture — BIOCRYPT DNASSF System")
    layers = [
        ("Layer 1 — CLI Interface",     "dnassf-cli  |  encrypt-auto  |  decrypt  |  workspace  |  list-databank",        F_BLUE,   B_BLUE),
        ("Layer 2 — Format & Encoding", "format.rs  |  FASTA/FASTQ/GenBank detection  |  UTF-8/16/ASCII encoding",         F_GREEN,  B_GREEN),
        ("Layer 3 — Compression",       "dna.rs  |  2-bit DNA Packing (A=00 C=01 G=10 T=11)  |  LZ4 Compression",          F_YELLOW, B_DARK),
        ("Layer 4 — Cryptographic Core","aead.rs  |  AES-256-GCM AEAD  |  keyex.rs  |  X25519 ECDH  |  HKDF-SHA256",       F_PURPLE, B_PURPLE),
        ("Layer 5 — Storage & Sharing", "databank/  |  dnassf.db (SQLite)  |  .dnassf files  |  wrap.rs  |  Age .key.age", F_PINK,   B_RED),
    ]
    y = Inches(1.05)
    for title, detail, fill, border in layers:
        sh = slide.shapes.add_shape(1, Inches(0.15), y, W-Inches(0.3), Inches(0.9))
        sh.fill.solid(); sh.fill.fore_color.rgb = fill
        sh.line.color.rgb = border; sh.line.width = Pt(1.5)
        tf = sh.text_frame; tf.word_wrap = True
        p0 = tf.paragraphs[0]; p0.alignment = PP_ALIGN.CENTER
        r0 = p0.add_run(); r0.text = title
        r0.font.size = Pt(10.5); r0.font.bold = True
        r0.font.color.rgb = C_BODY; r0.font.name = FONT
        p1 = tf.add_paragraph(); p1.alignment = PP_ALIGN.CENTER
        r1 = p1.add_run(); r1.text = detail
        r1.font.size = Pt(8.5); r1.font.color.rgb = C_BODY; r1.font.name = FONT
        y += Inches(0.95)

    # Arrows between layers
    for ay in [Inches(1.97), Inches(2.92), Inches(3.87), Inches(4.82)]:
        arrow_down(slide, Inches(4.95), ay)

    # Side annotations
    anns = [
        (Inches(0.15), Inches(1.55), "User\nInterface"),
        (Inches(0.15), Inches(2.50), "Format\nIntelligence"),
        (Inches(0.15), Inches(3.45), "Storage\nEfficiency"),
        (Inches(0.15), Inches(4.40), "Security\nCore"),
        (Inches(0.15), Inches(5.35), "Persistence\n& Sharing"),
    ]

# ═══════════════════════════════════════════
# DIAGRAM 2 — FLOWCHART (Encryption Workflow)
# ═══════════════════════════════════════════
def draw_flowchart(slide):
    section_bar(slide, "Flowchart — BIOCRYPT Encryption Workflow")
    # Left column (x=0.2), Right column (x=5.15)
    lx, rx = Inches(0.2), Inches(5.15)
    bw, bh = Inches(4.6), Inches(0.52)
    dw, dh = Inches(4.6), Inches(0.62)

    # ── LEFT COLUMN ──────────────────────────
    y = Inches(0.98)
    oval(slide, lx+Inches(1.3), y, Inches(2.0), Inches(0.38), "START", F_GREEN, B_GREEN, fs=10, bold=True)
    y += Inches(0.45); arrow_down(slide, lx+Inches(2.3), y)
    y += Inches(0.12)
    box(slide, lx, y, bw, bh, "Input: DNA File (FASTA / FASTQ / GenBank)", F_BLUE, B_BLUE, fs=9)
    y += bh + Inches(0.05); arrow_down(slide, lx+Inches(2.3), y)
    y += Inches(0.12)
    box(slide, lx, y, bw, bh, "Detect File Encoding\n(UTF-8 / UTF-16 LE/BE / ASCII via BOM)", F_BLUE, B_BLUE, fs=9)
    y += bh + Inches(0.05); arrow_down(slide, lx+Inches(2.3), y)
    y += Inches(0.12)
    diamond(slide, lx, y, dw, dh, "Is UTF-16?", fs=9)
    y += dh + Inches(0.05)
    label(slide, lx+Inches(4.65), y-Inches(0.45), Inches(0.5), Inches(0.3), "Yes→\nDecode", fs=7, fc=B_RED)
    arrow_down(slide, lx+Inches(2.3), y)
    y += Inches(0.12)
    box(slide, lx, y, bw, bh, "Detect Biological Format\n(FASTA / FASTQ / GenBank)", F_BLUE, B_BLUE, fs=9)
    y += bh + Inches(0.05); arrow_down(slide, lx+Inches(2.3), y)
    y += Inches(0.12)
    diamond(slide, lx, y, dw, dh, "Is RNA? (U bases found?)", fs=9)
    y += dh + Inches(0.05)
    label(slide, lx+Inches(4.65), y-Inches(0.45), Inches(0.5), Inches(0.3), "Yes→\nU→T", fs=7, fc=B_RED)
    arrow_down(slide, lx+Inches(2.3), y)
    y += Inches(0.12)
    box(slide, lx, y, bw, bh, "2-Bit DNA Packing\n(A=00, C=01, G=10, T=11)", F_YELLOW, B_DARK, fs=9)

    # ── RIGHT COLUMN ─────────────────────────
    y2 = Inches(0.98)
    diamond(slide, rx, y2, dw, dh, "--compress flag set?", fs=9)
    y2 += dh + Inches(0.05)
    label(slide, rx+Inches(4.65), y2-Inches(0.45), Inches(0.5), Inches(0.3), "No→\nSkip", fs=7, fc=B_GREEN)
    arrow_down(slide, rx+Inches(2.3), y2)
    y2 += Inches(0.12)
    box(slide, rx, y2, bw, bh, "LZ4 Compression\n(6–8× ratio on FASTA)", F_YELLOW, B_DARK, fs=9)
    y2 += bh + Inches(0.05); arrow_down(slide, rx+Inches(2.3), y2)
    y2 += Inches(0.12)
    box(slide, rx, y2, bw, bh, "Generate X25519 Keypair\n(Private key stays on device)", F_PURPLE, B_PURPLE, fs=9)
    y2 += bh + Inches(0.05); arrow_down(slide, rx+Inches(2.3), y2)
    y2 += Inches(0.12)
    box(slide, rx, y2, bw, bh, "HKDF-SHA256 Key Derivation\n(SharedSecret + context → AES-256 key)", F_PURPLE, B_PURPLE, fs=9)
    y2 += bh + Inches(0.05); arrow_down(slide, rx+Inches(2.3), y2)
    y2 += Inches(0.12)
    box(slide, rx, y2, bw, bh, "AES-256-GCM Encryption\n(Format metadata as AAD)", F_PURPLE, B_PURPLE, fs=9, bold=False)
    y2 += bh + Inches(0.05); arrow_down(slide, rx+Inches(2.3), y2)
    y2 += Inches(0.12)
    diamond(slide, rx, y2, dw, dh, "--recipient-age-pub provided?", fs=9)
    y2 += dh + Inches(0.05)
    label(slide, rx+Inches(4.65), y2-Inches(0.45), Inches(0.6), Inches(0.3), "Yes→\n.key.age", fs=7, fc=B_BLUE)
    arrow_down(slide, rx+Inches(2.3), y2)
    y2 += Inches(0.12)
    box(slide, rx, y2, bw, bh, "Store .dnassf in Databank\n(Update dnassf.db metadata)", F_TEAL, B_TEAL, fs=9)
    y2 += bh + Inches(0.05); arrow_down(slide, rx+Inches(2.3), y2)
    y2 += Inches(0.12)
    oval(slide, rx+Inches(1.3), y2, Inches(2.0), Inches(0.38), "END", F_GREEN, B_GREEN, fs=10, bold=True)

    # Cross-column connector label
    label(slide, Inches(4.85), Inches(5.5), Inches(0.5), Inches(0.3), "──►", fs=12, fc=B_DARK)
    label(slide, Inches(4.6), Inches(5.6), Inches(1.0), Inches(0.25), "(continues →)", fs=7, fc=C_BODY)

# ═══════════════════════════════════════════
# DIAGRAM 3 — DFD LEVEL 0 + LEVEL 1
# ═══════════════════════════════════════════
def draw_dfd(slide):
    section_bar(slide, "Data Flow Diagram — Level 0 (Context) & Level 1 (System)")

    # ── DFD Level 0 — Left half ─────────────
    label(slide, Inches(0.15), Inches(0.97), Inches(4.7), Inches(0.28),
          "DFD LEVEL 0 — Context Diagram", fs=9, fc=C_HEAD, bold=True)

    # Central process
    oval(slide, Inches(1.5), Inches(2.8), Inches(2.0), Inches(0.9),
         "BIOCRYPT\nSystem", F_PURPLE, B_PURPLE, fs=9, bold=True)

    # External entities
    box(slide, Inches(0.1), Inches(1.3), Inches(1.3), Inches(0.6),
        "Researcher\n(User)", F_BLUE, B_BLUE, fs=8)
    box(slide, Inches(3.5), Inches(1.3), Inches(1.2), Inches(0.6),
        "Recipient\n(Lab)", F_BLUE, B_BLUE, fs=8)
    box(slide, Inches(0.1), Inches(4.3), Inches(1.3), Inches(0.6),
        "GenBank /\nFASTA File", F_GREEN, B_GREEN, fs=8)
    box(slide, Inches(3.5), Inches(4.3), Inches(1.2), Inches(0.6),
        "Sys Admin\n(Audit)", F_GREY, B_DARK, fs=8)

    # Flow arrows + labels
    flows = [
        (Inches(1.4), Inches(1.55), Inches(1.7), Inches(2.95), "DNA file"),
        (Inches(2.5), Inches(2.95), Inches(3.45), Inches(1.6), ".dnassf\n.key.age"),
        (Inches(1.4), Inches(4.45), Inches(1.7), Inches(3.75), "Plaintext\nDNA"),
        (Inches(2.5), Inches(3.5), Inches(3.45), Inches(4.45), "Audit\nlog"),
    ]
    for x1, y1, x2, y2, txt in flows:
        hline(slide, min(x1,x2), (y1+y2)/2, abs(x2-x1), B_DARK)
        label(slide, (x1+x2)/2-Inches(0.3), (y1+y2)/2-Inches(0.25),
              Inches(0.8), Inches(0.3), txt, fs=7, fc=C_HEAD)

    # Divider
    vline(slide, Inches(4.95), Inches(0.95), Inches(6.1), B_DARK)

    # ── DFD Level 1 — Right half ─────────────
    label(slide, Inches(5.05), Inches(0.97), Inches(4.7), Inches(0.28),
          "DFD LEVEL 1 — System Processes", fs=9, fc=C_HEAD, bold=True)

    procs = [
        (Inches(5.15), Inches(1.3),  Inches(2.0), Inches(0.55), "P1: Format &\nEncoding Detect", F_BLUE, B_BLUE),
        (Inches(7.55), Inches(1.3),  Inches(2.2), Inches(0.55), "P2: 2-bit Pack\n+ LZ4 Compress", F_YELLOW, B_DARK),
        (Inches(5.15), Inches(2.35), Inches(2.0), Inches(0.55), "P3: X25519 ECDH\nKey Exchange",   F_PURPLE, B_PURPLE),
        (Inches(7.55), Inches(2.35), Inches(2.2), Inches(0.55), "P4: AES-256-GCM\nEncrypt",        F_PURPLE, B_PURPLE),
        (Inches(5.15), Inches(3.4),  Inches(2.0), Inches(0.55), "P5: Age Key\nWrapping",           F_PINK,   B_RED),
        (Inches(7.55), Inches(3.4),  Inches(2.2), Inches(0.55), "P6: Databank\nStorage",           F_TEAL,   B_TEAL),
    ]
    for px, py, pw, ph, ptxt, pf, pb in procs:
        oval(slide, px, py, pw, ph, ptxt, pf, pb, fs=8)

    # Data stores
    stores = [
        (Inches(5.5),  Inches(4.6), Inches(1.6), Inches(0.45), "DS1: dnassf.db"),
        (Inches(7.65), Inches(4.6), Inches(1.6), Inches(0.45), "DS2: databank/"),
    ]
    for sx, sy, sw, sh_h, stxt in stores:
        box(slide, sx, sy, sw, sh_h, stxt, F_GREY, B_DARK, fs=8)
        hline(slide, sx, sy, sw, B_DARK)

    # Flow arrows between processes (horizontal connectors)
    for row_y, x1, x2 in [(Inches(1.58), Inches(7.15), Inches(7.55)),
                           (Inches(2.62), Inches(7.15), Inches(7.55))]:
        hline(slide, x1, row_y, x2-x1, B_DARK)
        arrow_right(slide, x2-Inches(0.12), row_y-Inches(0.08))

    # Vertical flows P1→P3, P2→P4, P3→P5, P4→P6
    for cx, y1, y2 in [(Inches(6.15), Inches(1.85), Inches(2.35)),
                       (Inches(8.65), Inches(1.85), Inches(2.35)),
                       (Inches(6.15), Inches(2.9),  Inches(3.4)),
                       (Inches(8.65), Inches(2.9),  Inches(3.4)),
                       (Inches(6.15), Inches(3.95), Inches(4.6)),
                       (Inches(8.65), Inches(3.95), Inches(4.6))]:
        vline(slide, cx, y1, y2-y1, B_DARK)
        arrow_down(slide, cx-Inches(0.07), y2-Inches(0.15))

# ═══════════════════════════════════════════
# DIAGRAM 4 — ER DIAGRAM
# ═══════════════════════════════════════════
def draw_er(slide):
    section_bar(slide, "ER Diagram — BIOCRYPT Database Entities & Relationships")

    entities = {
        "DataRecord":  (Inches(0.2),  Inches(1.1), ["id (PK)", "filename", "format", "encoding", "compressed", "nonce", "key_hash", "timestamp"]),
        "Workspace":   (Inches(3.5),  Inches(1.1), ["ws_id (PK)", "name", "owner", "created_at", "serializer"]),
        "Sequence":    (Inches(6.8),  Inches(1.1), ["seq_id (PK)", "ws_id (FK)", "label", "format", "size_bytes", "created_at"]),
        "Recipient":   (Inches(0.2),  Inches(4.6), ["rec_id (PK)", "record_id (FK)", "pubkey_hash", "age_file_path"]),
        "KeyPair":     (Inches(3.5),  Inches(4.6), ["kp_id (PK)", "public_key", "secret_key_hash", "created_at"]),
        "AuditLog":    (Inches(6.8),  Inches(4.6), ["log_id (PK)", "record_id (FK)", "operation", "user", "timestamp"]),
    }

    ew, row_h = Inches(3.0), Inches(0.32)
    for ename, (ex, ey, attrs) in entities.items():
        eh = Inches(0.42) + len(attrs) * row_h
        # Header
        sh = slide.shapes.add_shape(1, ex, ey, ew, Inches(0.42))
        sh.fill.solid(); sh.fill.fore_color.rgb = C_TITLE
        sh.line.color.rgb = B_PURPLE; sh.line.width = Pt(1.5)
        label(slide, ex+Inches(0.05), ey+Inches(0.06), ew-Inches(0.1), Inches(0.3),
              ename, fs=10, fc=F_WHITE, bold=True, align=PP_ALIGN.CENTER)
        # Attributes
        for ai, attr in enumerate(attrs):
            ay = ey + Inches(0.42) + ai * row_h
            abg = F_PURPLE if 'PK' in attr else F_BLUE if 'FK' in attr else F_WHITE
            sh2 = slide.shapes.add_shape(1, ex, ay, ew, row_h)
            sh2.fill.solid(); sh2.fill.fore_color.rgb = abg
            sh2.line.color.rgb = B_BLUE; sh2.line.width = Pt(0.5)
            label(slide, ex+Inches(0.1), ay+Inches(0.04), ew-Inches(0.15), row_h-Inches(0.06),
                  attr, fs=8, fc=C_BODY)

    # Relationship lines
    rels = [
        (Inches(3.2), Inches(2.2), Inches(3.5), Inches(2.2), "has"),
        (Inches(6.5), Inches(2.2), Inches(6.8), Inches(2.2), "contains"),
        (Inches(1.7), Inches(4.2), Inches(1.7), Inches(4.6), "wrapped by"),
        (Inches(5.0), Inches(4.2), Inches(5.0), Inches(4.6), "uses"),
        (Inches(8.3), Inches(4.2), Inches(8.3), Inches(4.6), "audits"),
    ]
    for x1, y1, x2, y2, rtxt in rels:
        if abs(x2-x1) > abs(y2-y1):
            hline(slide, min(x1,x2), y1, abs(x2-x1), B_DARK)
            mx, my = (x1+x2)/2-Inches(0.2), y1-Inches(0.2)
        else:
            vline(slide, x1, min(y1,y2), abs(y2-y1), B_DARK)
            mx, my = x1+Inches(0.05), (y1+y2)/2-Inches(0.1)
        label(slide, mx, my, Inches(0.8), Inches(0.2), rtxt, fs=7, fc=C_HEAD, bold=True)

    # Legend
    for lx, lf, ltxt in [(Inches(0.2), C_TITLE, "■ PK = Primary Key"),
                          (Inches(2.2), B_BLUE,  "■ FK = Foreign Key"),
                          (Inches(4.2), B_DARK,  "■ Regular Attribute")]:
        label(slide, lx, Inches(7.1), Inches(2.0), Inches(0.25), ltxt, fs=8, fc=lf, bold=True)

# ═══════════════════════════════════════════
# DIAGRAM 5 — USE CASE DIAGRAM (graphical)
# ═══════════════════════════════════════════
def draw_usecase(slide):
    section_bar(slide, "Use Case Diagram — BIOCRYPT System Actors & Use Cases")

    # System boundary
    sh = slide.shapes.add_shape(1, Inches(2.0), Inches(1.0), Inches(7.7), Inches(6.0))
    sh.fill.background(); sh.line.color.rgb = B_DARK; sh.line.width = Pt(1.5)
    label(slide, Inches(5.0), Inches(1.02), Inches(2.5), Inches(0.28),
          "«BIOCRYPT System»", fs=8, fc=C_HEAD, bold=True, align=PP_ALIGN.CENTER)

    # Actors (left)
    left_actors = [
        (Inches(0.1), Inches(1.8), "Researcher"),
        (Inches(0.1), Inches(3.5), "Lab Admin"),
        (Inches(0.1), Inches(5.2), "Clinician"),
    ]
    for ax, ay, aname in left_actors:
        oval(slide, ax+Inches(0.15), ay, Inches(0.7), Inches(0.55),
             aname, F_BLUE, B_BLUE, fs=7, bold=True)

    # Actor right
    oval(slide, Inches(9.15), Inches(3.3), Inches(0.7), Inches(0.55),
         "Sys\nAdmin", F_GREY, B_DARK, fs=7, bold=True)

    # Use cases inside boundary
    ucs = [
        (Inches(2.15), Inches(1.35), "UC1: Encrypt DNA/RNA File"),
        (Inches(5.65), Inches(1.35), "UC2: Age Key Wrapping"),
        (Inches(2.15), Inches(2.15), "UC3: Detect Format (FASTA/FASTQ/GB)"),
        (Inches(5.65), Inches(2.15), "UC4: Auto-Detect Encoding"),
        (Inches(2.15), Inches(2.95), "UC5: Decrypt & Verify"),
        (Inches(5.65), Inches(2.95), "UC6: Share with Recipient"),
        (Inches(2.15), Inches(3.75), "UC7: Store in Databank"),
        (Inches(5.65), Inches(3.75), "UC8: Inspect File Metadata"),
        (Inches(2.15), Inches(4.55), "UC9: Create Workspace"),
        (Inches(5.65), Inches(4.55), "UC10: Add Sequence to Workspace"),
        (Inches(2.15), Inches(5.35), "UC11: RNA U→T Conversion"),
        (Inches(5.65), Inches(5.35), "UC12: Audit / List Databank"),
        (Inches(4.0),  Inches(6.15), "UC13: LZ4 + 2-bit Compress"),
    ]
    for ux, uy, utxt in ucs:
        oval(slide, ux, uy, Inches(3.3), Inches(0.55), utxt,
             F_PURPLE, B_PURPLE, fs=7.5)

    # Actor-to-UC connection lines (simplified)
    actor_uc_lines = [
        (Inches(0.85), Inches(2.08), Inches(2.15), Inches(1.62)),
        (Inches(0.85), Inches(2.08), Inches(2.15), Inches(2.42)),
        (Inches(0.85), Inches(2.08), Inches(2.15), Inches(3.22)),
        (Inches(0.85), Inches(3.78), Inches(2.15), Inches(4.02)),
        (Inches(0.85), Inches(3.78), Inches(2.15), Inches(5.62)),
        (Inches(0.85), Inches(5.48), Inches(2.15), Inches(2.42+2.1)),
        (Inches(9.15), Inches(3.58), Inches(8.95), Inches(4.02)),
        (Inches(9.15), Inches(3.58), Inches(8.95), Inches(5.62)),
    ]
    for x1, y1, x2, y2 in actor_uc_lines:
        hline(slide, min(x1,x2), (y1+y2)/2, abs(x2-x1), B_DARK)

# ═══════════════════════════════════════════
# DIAGRAM 6 — COLLABORATION DIAGRAM
# ═══════════════════════════════════════════
def draw_collaboration(slide):
    section_bar(slide, "Collaboration (Communication) Diagram — Encryption Sequence")

    objs = {
        ":Researcher":     (Inches(0.15), Inches(1.3)),
        ":CLI":            (Inches(3.5),  Inches(1.3)),
        ":FormatDetector": (Inches(7.0),  Inches(1.3)),
        ":Compressor":     (Inches(7.0),  Inches(3.3)),
        ":Encryptor":      (Inches(3.5),  Inches(3.3)),
        ":KeyManager":     (Inches(0.15), Inches(3.3)),
        ":Databank":       (Inches(3.5),  Inches(5.4)),
    }
    ow, oh = Inches(2.5), Inches(0.55)
    pos = {}
    for name, (ox, oy) in objs.items():
        box(slide, ox, oy, ow, oh, name, F_BLUE, B_BLUE, fs=9, bold=True)
        pos[name] = (ox + ow/2, oy + oh/2)

    # Links (edges) between objects with message labels
    links = [
        (":Researcher",    ":CLI",           "1: encrypt-auto -i file.fasta"),
        (":CLI",           ":FormatDetector","2: detect_format(bytes)"),
        (":FormatDetector",":CLI",           "3: FormatInfo{FASTA, UTF-8, DNA}"),
        (":CLI",           ":Compressor",    "4: compress(pack_dna(seq))"),
        (":Compressor",    ":Encryptor",     "5: compressed_data"),
        (":CLI",           ":KeyManager",    "6: generate_keypair()"),
        (":KeyManager",    ":Encryptor",     "7: (pub_key, session_key)"),
        (":Encryptor",     ":CLI",           "8: (ciphertext, nonce, tag)"),
        (":CLI",           ":Databank",      "9: store(.dnassf, metadata)"),
        (":Databank",      ":Researcher",    "10: success + secret_key"),
    ]
    for src, dst, msg in links:
        sx, sy = pos[src]; dx, dy = pos[dst]
        mx = (sx+dx)/2 - Inches(0.8); my = (sy+dy)/2 - Inches(0.15)
        hline(slide, min(sx,dx), (sy+dy)/2, abs(dx-sx), B_DARK) if abs(dx-sx)>abs(dy-sy) \
            else vline(slide, (sx+dx)/2, min(sy,dy), abs(dy-sy), B_DARK)
        label(slide, mx, my, Inches(2.2), Inches(0.28), msg, fs=7, fc=C_HEAD)

# ═══════════════════════════════════════════
# DIAGRAM 7 — SEQUENCE DIAGRAM
# ═══════════════════════════════════════════
def draw_sequence(slide):
    section_bar(slide, "Sequence Diagram — BIOCRYPT Encryption & Decryption Flow")

    actors = ["Researcher", "CLI", "Format\nDetector", "Compressor", "Encryptor", "KeyMgr", "Databank"]
    n = len(actors)
    xs = [Inches(0.3 + i * 1.35) for i in range(n)]
    top_y = Inches(1.05); line_h = Inches(5.9); box_h = Inches(0.42)

    # Actor boxes + lifelines
    for i, (ax, aname) in enumerate(zip(xs, actors)):
        box(slide, ax-Inches(0.55), top_y, Inches(1.1), box_h,
            aname, F_BLUE, B_BLUE, fs=7.5, bold=True)
        # Dashed lifeline
        for seg_y in range(15):
            sy = top_y + box_h + Inches(seg_y * 0.38)
            if sy < top_y + line_h:
                sh = slide.shapes.add_shape(1, ax-Pt(0.5), sy, Pt(1), Inches(0.18))
                sh.fill.solid(); sh.fill.fore_color.rgb = B_DARK
                sh.line.fill.background()

    # Messages (horizontal arrows)
    msgs = [
        (0, 1, Inches(1.7),  "1: encrypt-auto -i dna.fasta --compress"),
        (1, 2, Inches(2.1),  "2: detect_format(bytes)"),
        (2, 1, Inches(2.45), "3: {FASTA, UTF-8, DNA}"),
        (1, 3, Inches(2.8),  "4: compress(pack_dna(seq))"),
        (3, 4, Inches(3.15), "5: compressed_payload"),
        (1, 5, Inches(3.5),  "6: generate_keypair()"),
        (5, 4, Inches(3.85), "7: session_key"),
        (4, 1, Inches(4.2),  "8: (ciphertext, nonce, tag)"),
        (1, 6, Inches(4.55), "9: store(.dnassf, metadata)"),
        (6, 0, Inches(4.9),  "10: ✓ OK + secret_key"),
        (0, 1, Inches(5.3),  "11: decrypt -i x.dnassf --x25519-secret <key>"),
        (1, 4, Inches(5.65), "12: aes_gcm_decrypt(ct, key, nonce, tag)"),
        (4, 1, Inches(6.0),  "13: plaintext DNA (verified)"),
        (1, 0, Inches(6.35), "14: ✓ recovered.fasta"),
    ]
    for ai, bi, my, mtxt in msgs:
        ax = xs[ai]; bx = xs[bi]
        col = B_RED if "decrypt" in mtxt.lower() or "recover" in mtxt.lower() else B_DARK
        hline(slide, min(ax,bx), my, abs(bx-ax), col)
        arrow_right(slide, max(ax,bx)-Inches(0.12), my-Inches(0.08)) if bx > ax \
            else label(slide, min(ax,bx)-Inches(0.1), my-Inches(0.08), Inches(0.15), Inches(0.2), "◄", fs=7, fc=col)
        lx = min(ax,bx)+Inches(0.05); label(slide, lx, my-Inches(0.24), Inches(2.5), Inches(0.22),
                                             mtxt, fs=6.5, fc=C_HEAD)

# ═══════════════════════════════════════════
# INSERT ALL DIAGRAM SLIDES
# ═══════════════════════════════════════════
INSERT_AFTER = 11   # Insert after slide 11 (index 10) = "Architecture/Methodology"

diagram_definitions = [
    ("System Architecture — Five-Layer Design",     draw_layered),
    ("Flowchart — Encryption Workflow",             draw_flowchart),
    ("Data Flow Diagram — DFD Level 0 & Level 1",  draw_dfd),
    ("ER Diagram — Database Entity Design",         draw_er),
    ("Use Case Diagram — BIOCRYPT Actors & Cases",  draw_usecase),
    ("Collaboration Diagram — Object Communication",draw_collaboration),
    ("Sequence Diagram — Encryption & Decryption",  draw_sequence),
]

for i, (title, draw_fn) in enumerate(diagram_definitions):
    pos = INSERT_AFTER + i   # Insert each one after the previous
    slide = make_slide(prs, title, pos, template_idx=11)
    draw_fn(slide)
    print(f"✓ Inserted slide {pos+1}: {title}")

prs.save(DST)
total = len(prs.slides)
print(f"\n✅ Saved: {DST}  ({total} slides total)")
