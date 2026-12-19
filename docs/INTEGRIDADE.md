# O que significa guardar "íntegro" (e do que dá para abrir mão)

> Documento de decisão. Criado em 19/12/2026 a partir do primeiro arquivo real: o cartaz da pesquisa do xBRL.
> Meta do Robert: **guardar coisas**. A pergunta é: guardar o quê, exatamente?

---

## 1. "Íntegro" tem 5 significados diferentes

Quando a gente diz "quero o arquivo íntegro", pode estar querendo dizer coisas bem diferentes. Cada uma custa um preço diferente.

| Nível | Nome | O que volta da blockchain | Como provar que é o mesmo | Do que você abre mão |
|---|---|---|---|---|
| **A** | **Idêntico** | O arquivo exato, byte por byte | O SHA-256 bate com o original | Nada |
| **B** | **Mesmo visual** | Um PDF que parece igual na tela e na impressão, mas é diferente por dentro | Comparando as imagens das páginas | Os "bastidores" do arquivo (metadados, estrutura interna) |
| **C** | **Mesma receita** | O código que gerou o arquivo (HTML/CSS/JS). Abre no navegador e gera o cartaz de novo | Olhando | Fontes e detalhes de desenho que dependem do aparelho que abre |
| **D** | **Mesmo conteúdo** | Só o texto e o link | Lendo | Todo o design |
| **E** | **Só a prova** | Nada; só o "carimbo" (hash) | Você mostra o arquivo guardado por você, e qualquer pessoa confere o hash | O arquivo fica com você, não na blockchain |

**Pergunta para fazer antes de gravar qualquer coisa:**
> "Daqui a 20 anos, o que eu preciso que exista? O arquivo exato, a aparência, o conteúdo, ou só a prova de que ele existia nesta data?"

---

## 2. Estudo de caso: `cartaz.pdf` (pesquisa do xBRL)

- Tamanho: **181.110 bytes** (2 páginas A4, gerado pelo Chrome a partir de `xBRL/pesquisa/qr.html`)
- SHA-256: `2b5e3fec66b44404edb321ba2273b9f60736df9d55a714fa4d58cf66b717c438`

### 2.1 Raio-x: onde estão os bytes

| Peça | Tamanho descomprimido | Comprimido (brotli) |
|---|---|---|
| Desenho da página 1 (texto, QR code em vetor e uma textura de pontinhos no balão escuro: ~10 mil retângulos de 3×1) | 568.696 B | 17.078 B |
| Desenho da página 2 (8 cartõezinhos iguais) | 93.445 B | 11.290 B |
| Fontes embutidas (LiberationSerif e DejaVuSansMono, recortadas) | 16.716 B | 10.072 B |
| Imagens (emoji 👋 em bitmap, 3 cópias) | ~49 KB | ~7,7 KB |
| Resto (estrutura, fontes Type3 do Inter, metadados) | — | ~19 KB |

### 2.2 Medições de cada nível (19/12/2026)

| Nível | Técnica | Tamanho | Custo a 1 sat/vB | Em R$* |
|---|---|---|---|---|
| Hoje no laboratório | brotli direto no PDF | 124.127 B | ~31.356 sats | R$ 82,09 |
| **A. Idêntico** | **preflate + brotli** (ver 3.1) | **63.463 B** | **~16.166 sats** | **~R$ 42** |
| B. Mesmo visual | página virando imagem WebP (72 dpi, q30) | 55.394 B | ~14.150 sats | ~R$ 37 |
| B. Mesmo visual | tirar a textura de pontinhos | ~64.900 B | não ajudou | — |
| C. Receita mínima | `qr.html` + `cartaz.css` + `qr.js`, brotli | 2.247 B | ~862 sats | ~R$ 2,26 |
| C. Receita completa | + `wallet/estilo.css` + biblioteca do QR | 18.769 B | ~4.992 sats | ~R$ 13 |
| D. Conteúdo | texto + link, brotli | 335 B | ~384 sats | ~R$ 1,00 |
| E. Prova | SHA-256 (32 B) num OP_RETURN | 32 B | ~200–300 sats | < R$ 1 |

\* Pela mesma cotação que o laboratório do xBRL mostrou (31.356 sats ≈ R$ 82,09, ou seja ≈ R$ 0,0026 por sat). A 10 sat/vB, tudo fica 10x mais caro: o nível A sairia ~R$ 420.

### 2.3 O que aprendemos com esse arquivo

1. **Idêntico custa metade do que custa hoje.** Dá para gravar o cartaz **exato** (SHA-256 igual) em 63 KB, em vez dos 124 KB do laboratório. Ninguém perde nada.
2. **Perder qualidade quase não ajuda nesse tipo de PDF.** O cartaz é vetorial (desenhado com linhas, não com foto). Virar imagem economizou só 13% e deixou o cartaz borrado e o QR code arriscado. Tirar a textura não economizou nada, porque padrão repetido já comprime quase de graça. **Para PDF vetorial, o nível A é o ponto ideal.** Já para PDF escaneado ou cheio de foto, o nível B deve ganhar muito (ainda precisa medir).
3. **A receita é 28x menor que o arquivo idêntico**, mas tem uma pegadinha: o CSS usa as fontes **do sistema** (`ui-rounded`, `Iowan Old Style`...). No seu PC saiu Inter e Liberation; em outro aparelho sai outra fonte. Ela guarda o "jeitão", não a aparência exata.
4. **A prova é quase de graça e combina com tudo.** Dá para gravar o hash de **todo** arquivo que importa, e gravar o arquivo inteiro só daquilo que precisa existir na blockchain.

---

## 3. Como o nível A funciona (sem perder 1 bit)

### 3.1 O truque: desfazer a compressão do PDF e conseguir refazer igualzinho

1. O PDF guarda quase tudo em "streams" comprimidos com Deflate (o algoritmo do ZIP). Deflate é fraco; brotli é muito mais forte, mas **brotli não consegue comprimir o que já está comprimido**.
2. Então a gente **descomprime** cada stream (o cartaz vira ~734 KB de conteúdo "cru", que tem muita repetição).
3. O problema: para devolver o arquivo **idêntico**, teríamos que recomprimir cada stream exatamente como o Chrome fez. Testamos com o zlib padrão e só 94 de 99 streams bateram; os 5 maiores (82% dos bytes) **não bateram**, porque o Chrome usa uma versão própria do zlib.
4. A solução é o **preflate** (biblioteca da Microsoft, `preflate-rs`): ele descomprime e anota só as "diferenças" entre o que um compressor padrão faria e o que o Chrome fez. No cartaz, essas anotações deram só **3.307 bytes**.
5. Aí junta tudo (estrutura + conteúdo cru + anotações) e comprime com brotli: **63.463 bytes**.
6. Na volta: descomprime o brotli, refaz cada stream com as anotações, remonta o PDF. **Testado: SHA-256 idêntico ao original.**

Código da prova de conceito: [`experimentos/preflate-poc/`](../experimentos/preflate-poc/).

### 3.2 Cuidados antes de levar isso para a página

- **Licença (decidido em 19/12/2026: nada que prejudique o MIT):** o `preflate-rs` (Microsoft) é Apache-2.0, mas depende do `cabac`, que é **LGPL-3.0-or-later**, e essa dependência não é opcional. Embutir LGPL num arquivo WebAssembly único traz obrigações (permitir trocar a biblioteca), então **fica descartado**. Opções que restam:
  | Opção | Licença | Situação |
  |---|---|---|
  | `zthaw-preflate` 0.7.6 ("preflate-rs sem o cabac") | Apache-2.0 | Publicado por um terceiro desconhecido. **Precisa de auditoria antes de qualquer uso**; a compilação dele foi bloqueada pelas regras de segurança do ambiente de trabalho em 19/12 |
  | **Fazer o nosso fork do `preflate-rs`**, trocando só o codificador `cabac` por um próprio simples | Apache-2.0 (código da Microsoft) + MIT (nosso) | **Recomendado.** As correções do cartaz têm só 3 KB e depois passam pelo brotli, então um codificador simples custa pouco tamanho |
  
  Apache-2.0 é compatível com um projeto MIT: basta manter o aviso de licença e o arquivo NOTICE do código original.
- **Navegador:** é Rust, então dá para compilar para WebAssembly. Precisa testar tamanho e velocidade.
- **Decodificador eterno:** quem for abrir daqui a 20 anos vai precisar do "desfazedor" (brotli + preflate). Ele precisa ser gravado uma vez na blockchain também (ver ESTRATEGIA.md, seção 4).

---

## 4. Proposta de política para "guardar coisas"

Ainda **não é decisão**: é uma proposta para o Robert aprovar ou mudar.

1. **Todo arquivo que importa ganha o nível E** (hash na blockchain). Custo: centavos. Melhor ainda: juntar vários hashes numa árvore (Merkle) e gravar só a raiz, como faz o OpenTimestamps, então mil arquivos custam o mesmo que um.
2. **Arquivo que precisa existir para sempre ganha o nível A** (idêntico). A página mostra o custo antes e você decide caso a caso, como você mesmo disse: "depende da importância".
3. **Níveis B, C e D ficam como opção** quando o nível A for caro demais e o que importa for o conteúdo, não o arquivo exato.
4. **A página sempre mostra os 5 níveis lado a lado**, com tamanho e custo, para a escolha ser consciente.

---

## 5. Perguntas em aberto

1. A política da seção 4 faz sentido para você?
2. Os arquivos que você quer guardar são mais parecidos com este (gerados no computador) ou com fotos/escaneados? Isso muda qual nível compensa.
3. Quando o nível E é usado, **onde** você guarda o arquivo original para não perder? (Sem o original, o hash não prova nada.)
