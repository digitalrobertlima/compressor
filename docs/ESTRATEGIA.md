# Estratégia do compressor

> Documento vivo. Última revisão: 19/12/2026.
> Regra do projeto: cada decisão aqui precisa ter **pesquisa real ou medição** por trás, não achismo.

---

## 1. A verdade dura primeiro: o limite da física da informação

Antes de prometer "179 KB → 1 KB", é preciso entender uma lei que **nenhum** compressor do mundo consegue quebrar.

### 1.1 O princípio da casa dos pombos (explicado mastigado)

- 1 KB = 1.000 bytes = 8.000 bits. Com 8.000 bits dá para formar um número gigantesco de combinações diferentes, mas **finito**.
- Existem **muito mais** PDFs diferentes de 179 KB do que combinações possíveis de 1 KB.
- Então, se todo PDF de 179 KB coubesse em 1 KB **sem perder nada**, dois PDFs diferentes teriam que virar o mesmo 1 KB. Na hora de descomprimir, o programa não saberia qual dos dois devolver.
- Conclusão: **compressão sem perda não tem garantia de chegar em alvo nenhum**. Ela só funciona quando o arquivo tem repetição ou padrão (texto, por exemplo). Dados já comprimidos (JPEG, ZIP, o próprio PDF) quase não encolhem mais.

### 1.2 O PDF já vem comprimido

A maior parte do conteúdo de um PDF fica em "streams", e na grande maioria dos casos eles já estão comprimidos com Flate (o mesmo algoritmo do ZIP/gzip). Fotos dentro do PDF costumam estar em JPEG, que já descartou informação. Por isso "zipar um PDF" quase não muda nada.

### 1.3 O que isso significa para o projeto

O alvo de 1 KB só é alcançável de três jeitos:

1. O arquivo é **quase só texto curto** (≈ 1 página de texto comprimido cabe em ~1 KB).
2. Você **aceita perder algo** (layout, fontes, imagens, ou até ficar só com o resumo).
3. Você grava na blockchain **só a prova** (um hash de 32 bytes) e o arquivo fica em outro lugar.

A página precisa dizer isso para o usuário **com números**, em vez de fingir que comprimiu.

---

## 2. A escada de compressão

A ideia central: a página tenta cada degrau, do que não perde nada até o que perde mais, e **para no primeiro que bate o alvo**.

| Degrau | Nome | O que faz | Perde o quê? | Ganho típico |
|---|---|---|---|---|
| 0 | **Sem perda (bit a bit)** | Descomprime os streams do PDF e recomprime tudo junto com um algoritmo mais forte (brotli/xz/zstd). Guarda as correções para reconstruir o arquivo **idêntico byte a byte** (técnica *preflate*, testada: ver INTEGRIDADE.md) | Nada | 10% a 60%; no cartaz real, 181 KB → 63 KB (−65%) |
| 1 | **Sem perda visual** | Remove metadados, objetos duplicados, fontes repetidas; reorganiza em object streams | Nada que se veja (o arquivo não é mais idêntico byte a byte) | 5% a 30% extra |
| 2 | **Perda controlada** | Reduz resolução das imagens, troca para tons de cinza, usa JBIG2 para preto e branco, recorta fontes só para as letras usadas | Qualidade das imagens | Enorme em PDF com foto/scan |
| 3 | **Semântico** | Joga o PDF fora e guarda só **o texto + estrutura mínima** (títulos, parágrafos, tabelas) num formato próprio comprimido. O documento é "redesenhado" na hora de abrir | Fonte, layout exato, imagens | ~1 KB por página de texto |
| 4 | **Extremo** | Guarda só o essencial: resumo, dados-chave, ou imagem minúscula vetorizada | Quase tudo; fica a "essência" | Cabe em qualquer alvo |
| 5 | **Só a prova (âncora)** | Grava apenas o hash SHA-256 (32 bytes) do arquivo original. Prova que **aquele arquivo exato existia naquela data**, mas não guarda o conteúdo (é o que o projeto OpenTimestamps faz de graça) | O conteúdo fica fora da blockchain | Sempre 32 bytes |

### 2.1 Medição real (experimento de 19/12/2026)

Script em [`experimentos/medir.py`](../experimentos/medir.py). PDF de teste gerado com 12 seções de texto (só texto, sem imagens):

| Etapa | Tamanho |
|---|---|
| PDF original | 22.535 B |
| PDF com streams descomprimidos (qpdf) | 64.819 B |
| Degrau 0: PDF inteiro recomprimido, brotli 11 | **9.441 B** (−58%) |
| Degrau 0: mesmo, xz -9e | 9.512 B |
| Degrau 0: mesmo, zstd 22 | 9.696 B |
| Degrau 3: só o texto extraído, sem compressão | 44.658 B |
| Degrau 3: texto extraído, brotli 11 | **7.543 B** (−67%) |

**Cuidado ao ler esses números:** o texto de teste foi gerado sorteando palavras de um vocabulário pequeno, então ele é mais repetitivo que um texto real. Num documento real, espere ganhos **menores**. O próximo passo é medir com PDFs de verdade (o do Robert de 179 KB, um boleto, um contrato, um scan).

O que o experimento já mostra: **brotli venceu por pouco** do xz e do zstd. Isso bate com o que a PDF Association encontrou ao escolher o Brotli como novo filtro de compressão do PDF.

### 2.2 Por que brotli é o favorito (por enquanto)

- Ele traz um dicionário embutido de palavras e padrões comuns, então ganha mais em arquivos pequenos (exatamente o nosso caso).
- Está em todo navegador moderno, então o **decodificador já existe** em qualquer lugar.
- A PDF Association adotou Brotli como novo padrão de compressão sem perda dentro do PDF; testes publicados mostram arquivos de texto com cerca de 85% do tamanho do Flate.
- Alternativa a testar: **dicionário próprio** treinado em documentos em português (zstd suporta isso). Dá ganho grande em arquivo pequeno, mas o dicionário precisa ficar gravado também (pode ser gravado **uma vez** na blockchain e reaproveitado por todos os arquivos).

---

## 3. Quanto custa gravar no Bitcoin

### 3.1 As duas portas de entrada

| | **Inscrição (Ordinals, witness)** | **OP_RETURN** |
|---|---|---|
| Onde o dado fica | Na parte "witness" da transação | Numa saída que não pode ser gasta |
| Preço por byte | **1/4** (desconto do SegWit: 1 unidade de peso por byte, contra 4) | Preço cheio |
| Limite | Praticamente o bloco inteiro (~4 MB de peso), limite de política de ~400 KB por transação | Bitcoin Core v30 (out/2025) subiu o padrão de 83 bytes para 100.000 bytes |
| Transações | 2 (commit + reveal) | 1 |
| Polêmica | Parte da comunidade chama de "spam"; alguns nós (Bitcoin Knots) filtram | Mesma polêmica; o limite é configurável por cada nó |

**Conclusão:** para arquivo acima de algumas dezenas de bytes, **inscrição é ~4x mais barata**. OP_RETURN só compensa para coisas minúsculas, como o hash de 32 bytes do degrau 5.

### 3.2 Fórmula

```
vbytes (inscrição) ≈ bytes_do_arquivo / 4 + ~300   (custo fixo de commit + reveal, estimado)
vbytes (OP_RETURN) ≈ bytes_do_arquivo + ~250
custo em sats       = vbytes × taxa (sat/vB)
custo em US$        = sats / 100.000.000 × preço do BTC
```

### 3.3 Tabela (BTC ≈ US$ 45.000, preço de meados de dezembro/2026)

Inscrição (a opção mais barata):

| Tamanho | 1 sat/vB | 3 sat/vB | 10 sat/vB | 30 sat/vB |
|---|---|---|---|---|
| 1 KB | US$ 0,25 | US$ 0,74 | US$ 2,48 | US$ 7,42 |
| 5 KB | US$ 0,70 | US$ 2,09 | US$ 6,97 | US$ 20,93 |
| 20 KB | US$ 2,39 | US$ 7,15 | US$ 23,85 | US$ 71,55 |
| 179 KB (o PDF sem mexer) | US$ 20,27 | US$ 60,82 | US$ 202,73 | US$ 608,17 |

O mesmo 179 KB via OP_RETURN custaria de US$ 80 (1 sat/vB) a US$ 2.420 (30 sat/vB).

**Leitura:** com taxa baixa, gravar o PDF de 179 KB **inteiro** já custa ~US$ 20. A compressão é o que transforma isso em centavos, e é o que protege o usuário quando a taxa da rede dispara.

> Os valores são estimativas. O custo fixo de ~300 vB varia com o tipo de carteira, e o preço do BTC e a taxa mudam o tempo todo. A página vai buscar a taxa ao vivo (ex.: API pública do mempool.space, chamada direto do navegador).

---

## 4. O decodificador também precisa ser eterno

Gravar bytes comprimidos não adianta se, daqui a 20 anos, ninguém souber abri-los.

- **Brotli/xz/zstd:** formatos abertos e padronizados (brotli é a RFC 7932). Baixo risco.
- **Formato próprio (degrau 3):** risco alto se o decodificador sumir. Solução: gravar o **decodificador em si** (uma página HTML/JS minúscula) **uma única vez** como inscrição, e as inscrições de arquivos apontam para ele (o Ordinals tem "inscrições recursivas", que permitem uma inscrição carregar outra).
- Cada arquivo gravado leva um **cabeçalho mínimo** (poucos bytes): versão do formato, degrau usado, algoritmo, e o hash do original.

---

## 5. Arquitetura da página (rascunho)

Tudo no navegador, sem servidor, publicável no GitHub Pages:

```
[arquivo] → análise (tipo, tamanho, quanto é texto, quanto é imagem)
          → degrau 0 → cabe? ─sim→ resultado
          → degrau 1 → cabe? ─sim→ resultado
          → ...
          → degrau 5 (sempre cabe)
resultado → prévia do que será recuperado + tamanho + custo ao vivo + botão "baixar .bin"
```

Bibliotecas candidatas (todas rodam no navegador via WebAssembly ou JS puro, a confirmar):

- **pdf.js** (Mozilla): ler o PDF e extrair o texto.
- **MuPDF.js / qpdf-wasm**: descomprimir e reescrever o PDF.
- **brotli-wasm**, **xz/zstd em WASM**: compressão.

A página **não grava** na blockchain nesta primeira versão: ela gera o arquivo pronto e mostra o custo. A gravação em si (carteira, commit/reveal) fica para uma fase futura, porque mexe com dinheiro e precisa de muito cuidado.

---

## 6. Perguntas em aberto (precisam de resposta do Robert)

1. Qual é o PDF de 179 KB? É texto, scan, tem fotos? (Isso decide qual degrau é realista.)
2. Para esse uso, **perder o layout** e ficar só com o texto é aceitável? E só com o resumo?
3. O objetivo é **guardar o conteúdo** na blockchain ou **provar** que ele existia (degrau 5 resolve por quase nada)?
4. Só PDF, ou também imagem, texto, áudio?

---

## Fontes

- Bitcoin Core v30 e OP_RETURN: CoinDesk, The Block, Bitcoinist (out/2025)
- Desconto do witness e custo de inscrição: Bitcoin Magazine, Glassnode, bitcoin-protocol-guide
- Brotli no PDF: PDF Association, Artifex (MuPDF), heise
- Preço do BTC em dez/2026: Fortune (páginas diárias de preço), Bitcoin.com
