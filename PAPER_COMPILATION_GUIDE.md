# IEEE Paper Compilation Guide

## Compiling the LaTeX Paper to PDF

### Option 1: Using Online LaTeX Editors (Easiest)
1. Go to [Overleaf](https://www.overleaf.com/)
2. Create a new project → Upload Project
3. Upload `IEEE_Paper_BioPiracy_DNASSF.tex`
4. Click "Compile" - it will automatically download required IEEE templates
5. Download the generated PDF

### Option 2: Using Local LaTeX Installation

#### Windows (MiKTeX)
```powershell
# Install MiKTeX from: https://miktex.org/download

# Compile the paper
pdflatex IEEE_Paper_BioPiracy_DNASSF.tex
bibtex IEEE_Paper_BioPiracy_DNASSF
pdflatex IEEE_Paper_BioPiracy_DNASSF.tex
pdflatex IEEE_Paper_BioPiracy_DNASSF.tex
```

#### Linux (TeX Live)
```bash
# Install TeX Live
sudo apt-get install texlive-full

# Compile
pdflatex IEEE_Paper_BioPiracy_DNASSF.tex
bibtex IEEE_Paper_BioPiracy_DNASSF
pdflatex IEEE_Paper_BioPiracy_DNASSF.tex
pdflatex IEEE_Paper_BioPiracy_DNASSF.tex
```

#### macOS (MacTeX)
```bash
# Install MacTeX from: http://www.tug.org/mactex/

# Compile
pdflatex IEEE_Paper_BioPiracy_DNASSF.tex
bibtex IEEE_Paper_BioPiracy_DNASSF
pdflatex IEEE_Paper_BioPiracy_DNASSF.tex
pdflatex IEEE_Paper_BioPiracy_DNASSF.tex
```

### Option 3: Using Docker (Cross-Platform)
```bash
docker run --rm -v "x:/BioPiracy:/data" -w /data texlive/texlive:latest pdflatex IEEE_Paper_BioPiracy_DNASSF.tex
```

## File Structure After Compilation
After successful compilation, you'll have:
- `IEEE_Paper_BioPiracy_DNASSF.pdf` - **Final paper (submit this)**
- `IEEE_Paper_BioPiracy_DNASSF.aux` - Auxiliary file
- `IEEE_Paper_BioPiracy_DNASSF.log` - Compilation log
- `IEEE_Paper_BioPiracy_DNASSF.bbl` - Bibliography
- `IEEE_Paper_BioPiracy_DNASSF.blg` - Bibliography log

## IEEE Submission Guidelines
1. **Format**: PDF
2. **Template**: IEEEtran conference class (✓ included)
3. **Max Pages**: 6-8 pages (current: ~7-8 pages)
4. **Fonts**: Embedded (automatic with PDF compilation)
5. **Resolution**: 300+ DPI for figures

## Quick Commands
```powershell
# Compile on Windows (if LaTeX installed)
pdflatex IEEE_Paper_BioPiracy_DNASSF.tex

# Clean auxiliary files
Remove-Item *.aux, *.log, *.bbl, *.blg, *.out
```
