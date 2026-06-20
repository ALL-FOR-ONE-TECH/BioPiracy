import subprocess
import sys

try:
    import fitz  # PyMuPDF
except ImportError:
    subprocess.check_call([sys.executable, '-m', 'pip', 'install', 'PyMuPDF', '-q'])
    import fitz

doc = fitz.open(r'x:\BioPiracy\Final ai removel.pdf')
for page_num in range(len(doc)):
    page = doc[page_num]
    text = page.get_text()
    if text.strip():
        print(f"--- PAGE {page_num + 1} ---")
        print(text)
doc.close()
