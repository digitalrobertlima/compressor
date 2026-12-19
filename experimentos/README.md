# Experimentos

Scripts das medições citadas em `docs/ESTRATEGIA.md`.

## Como rodar (passo a passo)

1. Instale as dependências (Linux/WSL):
   ```bash
   sudo apt install qpdf
   pip install reportlab pypdf brotli zstandard
   ```
2. Gere o PDF de teste (ou use um PDF seu):
   ```bash
   python3 gerar_pdf_teste.py        # cria amostra.pdf
   ```
3. Meça:
   ```bash
   python3 medir.py amostra.pdf
   ```

O script mostra o tamanho original, o PDF descomprimido, o PDF recomprimido com xz/brotli/zstd (degrau 0) e só o texto extraído comprimido (degrau 3).
