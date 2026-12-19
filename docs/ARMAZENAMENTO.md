# Onde guardar: Bitcoin, IPFS, torrent (e Arweave)

> Criado em 19/12/2026. O que o Robert quer guardar: **coisas feitas no computador**, principalmente códigos, páginas web, ferramentas, PWAs e APKs. Ele gosta da ideia de IPFS e torrent, mas ainda não sabe como direcionar.

---

## 1. A verdade sobre IPFS e torrent: eles não guardam nada sozinhos

IPFS e torrent são ótimos para **achar e conferir** um arquivo, mas **não garantem que ele continue existindo**.

- **IPFS:** cada nó apaga de tempos em tempos o que não está "fixado" (*pinned*). Se ninguém fixar o seu arquivo num nó ligado, ele some. A própria documentação dos serviços de pinning é explícita: o IPFS é um protocolo, não um lugar de hospedagem, e não garante que o arquivo continue lá.
- **Torrent:** se não tiver ninguém semeando (*seed*), o torrent "morre".

Ou seja: **alguém precisa ficar ligado guardando**. Isso bate de frente com a regra do Robert de "nada de servidor 24h como ponto de falha". A saída é não depender de **um** guardião, mas de **vários**, e ter uma âncora que nunca morre.

### O lado bom: o nome do arquivo é o próprio conteúdo

- No IPFS, o endereço (CID) é calculado a partir do conteúdo.
- No torrent v2 (BEP 52), cada arquivo tem uma raiz de hash SHA-256 calculada a partir do conteúdo.
- Então, se você grava o **CID** e o **hash do torrent** no Bitcoin, qualquer pessoa, em qualquer época, consegue **procurar** o arquivo e **conferir** que é o original, venha de quem vier.

---

## 2. Proposta: 3 camadas

| Camada | Onde | O que vai | Por quê |
|---|---|---|---|
| **1. Âncora** | Bitcoin | O "cartão de identidade" de cada arquivo: SHA-256, CID do IPFS, hash do torrent, nome, data. E o **arquivo inteiro** só para coisas pequenas e críticas (o decodificador, a carteira de emergência) | Nunca some, ninguém apaga. Funciona como índice e prova |
| **2. Cópias** | IPFS + torrent | O arquivo inteiro (comprimido) | Barato. Vários guardiões ao mesmo tempo |
| **3. Guardiões** | Seu PC, seu servidor Oracle (já está ligado 24/7), um serviço de pinning gratuito, amigos | Fixam/semeiam as cópias | Se um cair, os outros seguram. Nenhum é ponto único de falha, porque a âncora diz o que procurar e como conferir |

**Opcional:** Arweave, uma rede em que se paga **uma vez** para guardar "para sempre" (o preço varia; o ArDrive cita uma faixa de US$ 3 a 8 por GB). Para os seus códigos, que comprimem para poucos MB, seriam centavos. É uma camada extra, não substitui as outras.

---

## 3. Quanto os seus tipos de arquivo encolhem (medição no repo xBRL)

| O quê | Tamanho | Comprimido (brotli) | No Bitcoin a 1 sat/vB* |
|---|---|---|---|
| Todo o código do xBRL (230 arquivos) | 6,1 MB | 1,43 MB (−76%) | ~R$ 940 |
| Mídia do xBRL (mp3, fontes, png) | 8,3 MB | 7,0 MB (−15%) | — |
| Carteira PWA (`wallet/`, sem ícones) | 1,1 MB | 277 KB | ~R$ 182 |
| Pasta `pesquisa/` | 30 KB | 8 KB | ~R$ 6 |

\* Mesma cotação do laboratório do xBRL (≈ R$ 0,0026 por sat).

**Conclusões:**
1. **Código comprime muito** (~4x). Mídia quase nada, porque já vem comprimida.
2. Projeto inteiro no Bitcoin fica caro (centenas de reais). Por isso vai para a camada 2, e no Bitcoin fica só a âncora (centavos).
3. **APK é um ZIP** (comprimido com Deflate, igual ao PDF). O truque do preflate também vale para ele, e é **obrigatório** que volte idêntico: a assinatura do APK cobre os bytes, então um APK "quase igual" não instala. A medir quando houver um APK de verdade.

---

## 4. Perguntas em aberto

1. Topa usar o servidor Oracle como um dos guardiões (IPFS + torrent)? Ele já está ligado; aqui ele vira **um** dos guardiões, não o único.
2. Usar um serviço de pinning gratuito como guardião extra é aceitável, sabendo que é uma empresa?
3. Arweave entra ou fica de fora?
