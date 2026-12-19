from reportlab.lib.pagesizes import A4
from reportlab.platypus import SimpleDocTemplate, Paragraph, Spacer
from reportlab.lib.styles import getSampleStyleSheet
import random
random.seed(1)
words="o a de que contrato cliente valor pagamento prazo pet banho tosa agendamento serviço responsável cláusula entrega data bitcoin bloco rede taxa arquivo documento página parte acordo".split()
st=getSampleStyleSheet()
doc=SimpleDocTemplate("amostra.pdf",pagesize=A4)
els=[]
for i in range(12):
    els.append(Paragraph(f"Seção {i+1}",st['Heading2']))
    for p in range(6):
        els.append(Paragraph(" ".join(random.choice(words) for _ in range(90)).capitalize()+".",st['BodyText']))
        els.append(Spacer(1,6))
doc.build(els)
