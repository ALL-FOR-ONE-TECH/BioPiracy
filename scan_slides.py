from pptx import Presentation
import sys

prs = Presentation(r'x:/BioPiracy/BIOCRYPT_Final.pptx')
with open('all_slides.txt', 'w', encoding='utf-8') as f:
    f.write(f'Total: {len(prs.slides)} slides\n\n')
    for i, slide in enumerate(prs.slides):
        f.write(f'=== SLIDE {i+1} ===\n')
        for sh in slide.shapes:
            if sh.has_text_frame:
                t = sh.text_frame.text.strip()
                if t:
                    f.write(f'  {t[:200]}\n')
        f.write('\n')
print('done')
