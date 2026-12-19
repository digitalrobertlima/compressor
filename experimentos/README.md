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

## Prova de conceito: PDF idêntico byte a byte (`preflate-poc/`)

Desfaz a compressão interna do PDF guardando só as "correções" necessárias para refazê-la igualzinho (biblioteca `preflate-rs`, da Microsoft).

1. Instale o Rust: https://rustup.rs
2. Compile:
   ```bash
   cd preflate-poc
   cargo build --release
   ```
3. Empacote e desempacote:
   ```bash
   ./target/release/pftest pack   cartaz.pdf cartaz.cpx
   ./target/release/pftest unpack cartaz.cpx  volta.pdf
   sha256sum cartaz.pdf volta.pdf      # os dois hashes têm que ser iguais
   ```
4. Meça o pacote comprimido:
   ```bash
   python3 ../medir_pacote.py cartaz.pdf cartaz.cpx
   ```
