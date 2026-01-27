# BIOCRYPT IEEE Paper - Compilation Guide

## Overview
This is the enhanced version of the BioPiracy DNASSF paper with **full TikZ architecture diagrams**.

**File:** `BIOCRYPT_IEEE_Paper_Full.tex`

## What's New in This Version

### 📊 Complete Architecture Diagrams (7 Figures)
1. **Figure 1**: Five-Layer Architecture Overview
2. **Figure 2**: Complete Encryption/Decryption Workflow (full-width)
3. **Figure 3**: Cryptographic Key Derivation Process
4. **Figure 4**: DNASSF File Format Structure
5. **Figure 5**: Workspace Database Architecture
6. **Figure 6**: Modular Project Architecture
7. **Figure 7**: Performance Benchmarks Chart

### ✨ Enhanced Features
- **TikZ/PGF Graphics**: All diagrams drawn programmatically
- **Professional Styling**: Color-coded layers and components
- **Three Authors**: Karthikeyan VV, Gowtham S, Gowtham P
- **Updated Title**: "BIOCRYPT: An Advanced DNA-Based Cryptographic Security Framework"
- **Performance Charts**: Bar chart visualization using pgfplots
- **Better Tables**: Using booktabs for professional formatting

## Compilation Instructions

### Option 1: Overleaf (Recommended - Easiest)
1. Go to [Overleaf](https://www.overleaf.com/)
2. Create New Project → Upload Project
3. Upload `BIOCRYPT_IEEE_Paper_Full.tex`
4. **Important**: Overleaf will automatically install all required packages
5. Click **Compile** (green button)
6. Download PDF

**Note**: Overleaf handles all TikZ and IEEE template dependencies automatically!

### Option 2: Local Compilation (Windows)

#### Prerequisites
```powershell
# Install MiKTeX (includes all LaTeX packages)
# Download from: https://miktex.org/download
```

#### Compile Commands
```powershell
# Navigate to project directory
cd x:\BioPiracy

# First compilation (generates aux files)
pdflatex BIOCRYPT_IEEE_Paper_Full.tex

# Process bibliography
bibtex BIOCRYPT_IEEE_Paper_Full

# Second compilation (resolves references)
pdflatex BIOCRYPT_IEEE_Paper_Full.tex

# Third compilation (finalizes everything)
pdflatex BIOCRYPT_IEEE_Paper_Full.tex
```

**Why 3 times?**
- 1st run: Generates structure and aux files
- 2nd run: Resolves cross-references and citations
- 3rd run: Finalizes page numbers and references

### Option 3: Linux (Ubuntu/Debian)

```bash
# Install full TeX Live distribution
sudo apt-get update
sudo apt-get install texlive-full

# Compile
cd /path/to/BioPiracy
pdflatex BIOCRYPT_IEEE_Paper_Full.tex
bibtex BIOCRYPT_IEEE_Paper_Full
pdflatex BIOCRYPT_IEEE_Paper_Full.tex
pdflatex BIOCRYPT_IEEE_Paper_Full.tex
```

### Option 4: macOS

```bash
# Install MacTeX
# Download from: http://www.tug.org/mactex/

# Compile
cd /path/to/BioPiracy
pdflatex BIOCRYPT_IEEE_Paper_Full.tex
bibtex BIOCRYPT_IEEE_Paper_Full
pdflatex BIOCRYPT_IEEE_Paper_Full.tex
pdflatex BIOCRYPT_IEEE_Paper_Full.tex
```

### Option 5: Docker (Cross-Platform)

```bash
# Pull LaTeX Docker image
docker pull texlive/texlive:latest

# Compile (Windows PowerShell)
docker run --rm -v "x:/BioPiracy:/data" -w /data texlive/texlive:latest bash -c "pdflatex BIOCRYPT_IEEE_Paper_Full.tex && bibtex BIOCRYPT_IEEE_Paper_Full && pdflatex BIOCRYPT_IEEE_Paper_Full.tex && pdflatex BIOCRYPT_IEEE_Paper_Full.tex"

# Compile (Linux/macOS)
docker run --rm -v "$(pwd):/data" -w /data texlive/texlive:latest bash -c "pdflatex BIOCRYPT_IEEE_Paper_Full.tex && bibtex BIOCRYPT_IEEE_Paper_Full && pdflatex BIOCRYPT_IEEE_Paper_Full.tex && pdflatex BIOCRYPT_IEEE_Paper_Full.tex"
```

## Required LaTeX Packages

The paper uses these packages (auto-installed by MiKTeX/Overleaf):
- `IEEEtran` - IEEE conference format
- `tikz` - Drawing diagrams
- `pgfplots` - Performance charts
- `booktabs` - Professional tables
- `amsmath, amssymb, amsfonts` - Mathematical symbols
- `listings` - Code formatting
- `xcolor` - Colors
- `hyperref` - Clickable links

## Output Files

After successful compilation:
```
BIOCRYPT_IEEE_Paper_Full.pdf    ← Main output (submit this!)
BIOCRYPT_IEEE_Paper_Full.aux    ← Auxiliary file
BIOCRYPT_IEEE_Paper_Full.log    ← Compilation log
BIOCRYPT_IEEE_Paper_Full.bbl    ← Bibliography
BIOCRYPT_IEEE_Paper_Full.blg    ← Bibliography log
BIOCRYPT_IEEE_Paper_Full.out    ← Hyperref output
```

## Troubleshooting

### Issue: "IEEEtran.cls not found"
**Solution**: Install IEEE templates
```powershell
# MiKTeX: Packages install automatically on first use
# Or manually: MiKTeX Console → Packages → Search "ieeetran" → Install
```

### Issue: TikZ diagrams not rendering
**Solution**: Ensure TikZ libraries are installed
```bash
# Linux
sudo apt-get install texlive-pictures

# Or use Overleaf (recommended)
```

### Issue: Compilation takes too long
**Solution**: This is normal for TikZ-heavy documents
- First compilation: ~30-60 seconds
- Subsequent compilations: ~15-30 seconds
- Use Overleaf for faster cloud compilation

### Issue: Bibliography not appearing
**Solution**: Run the full compilation sequence
```powershell
pdflatex → bibtex → pdflatex → pdflatex
```

## Clean Auxiliary Files

```powershell
# Windows PowerShell
Remove-Item BIOCRYPT_IEEE_Paper_Full.aux, BIOCRYPT_IEEE_Paper_Full.log, BIOCRYPT_IEEE_Paper_Full.bbl, BIOCRYPT_IEEE_Paper_Full.blg, BIOCRYPT_IEEE_Paper_Full.out

# Linux/macOS
rm BIOCRYPT_IEEE_Paper_Full.{aux,log,bbl,blg,out}
```

## Paper Specifications

- **Format**: IEEE Conference Paper
- **Template**: IEEEtran.cls
- **Estimated Pages**: 8-9 pages (with diagrams)
- **Columns**: 2-column format
- **Font**: Times Roman (automatic)
- **Figures**: 7 TikZ diagrams + 1 chart
- **Tables**: 4 tables
- **References**: 12 citations

## Submission Checklist

✅ PDF generated successfully  
✅ All figures visible and clear  
✅ All references cited  
✅ Author information correct  
✅ Abstract within 250 words  
✅ Keywords included  
✅ Page numbers present  
✅ No compilation warnings  

## Quick One-Line Compilation

```powershell
# Windows (if pdflatex installed)
pdflatex BIOCRYPT_IEEE_Paper_Full.tex && bibtex BIOCRYPT_IEEE_Paper_Full && pdflatex BIOCRYPT_IEEE_Paper_Full.tex && pdflatex BIOCRYPT_IEEE_Paper_Full.tex

# Or just use Overleaf! 🚀
```

## Diagram Customization

All diagrams are in TikZ format and can be easily customized:
- **Colors**: Defined at top of document
- **Sizes**: Adjust `scale` parameter in tikzpicture
- **Positions**: Modify `node distance` values
- **Styles**: Edit tikzset definitions

## Contact

For issues or questions about the paper:
- **Email**: developer@biopiracy.dev
- **Project**: BioPiracy DNASSF v1.0

---

**Pro Tip**: Use Overleaf for the easiest compilation experience. It handles all dependencies automatically and provides real-time preview!
