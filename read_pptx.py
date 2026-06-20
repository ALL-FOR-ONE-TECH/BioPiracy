from pptx import Presentation

prs = Presentation(r'x:/BioPiracy/BIOCRYPT_With_Diagrams.pptx')
with open('slides_dump.txt','w',encoding='utf-8') as f:
    for i, slide in enumerate(prs.slides):
        f.write(f'SLIDE_{i+1}\n')
        for shape in slide.shapes:
            if shape.has_text_frame:
                for para in shape.text_frame.paragraphs:
                    t = para.text.strip()
                    if t and len(t) > 3:
                        f.write(f'  {t[:150]}\n')
        f.write('\n')
print(f'Done. {len(prs.slides)} slides written.')
