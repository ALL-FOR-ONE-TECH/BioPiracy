"""
Inspect shapes cleanly with proper encoding
"""
from pptx import Presentation
from pptx.util import Pt
from pptx.dml.color import RGBColor
import sys

prs = Presentation(r'x:/BioPiracy/BIOCRYPT_With_Diagrams.pptx')

with open('shape_inspect.txt', 'w', encoding='utf-8') as f:
    for slide_idx in [1, 7, 9, 14, 15, 16, 17, 19]:  # slides 2,8,10,15,16,17,18,20
        slide = prs.slides[slide_idx]
        f.write(f'\n=== SLIDE {slide_idx+1} ===\n')
        for i, shape in enumerate(slide.shapes):
            f.write(f'  [{i}] name={shape.name!r} type={shape.shape_type} placeholder={shape.is_placeholder}\n')
            if shape.has_text_frame:
                for pi, para in enumerate(shape.text_frame.paragraphs):
                    txt = para.text.strip()
                    if txt:
                        f.write(f'       para[{pi}]: {txt[:100]!r}\n')
                        for ri, run in enumerate(para.runs):
                            try:
                                color = run.font.color.rgb
                            except:
                                color = 'theme'
                            sz = run.font.size
                            bold = run.font.bold
                            fname = run.font.name
                            f.write(f'         run[{ri}]: color={color} sz={sz} bold={bold} font={fname!r}\n')
            # Check position and size
            try:
                f.write(f'       pos=({shape.left/914400:.2f}\", {shape.top/914400:.2f}\") size=({shape.width/914400:.2f}\"x{shape.height/914400:.2f}\")\n')
            except:
                pass

print('Done - check shape_inspect.txt')
