# Diário de bordo

Registro do que foi feito e decidido, em ordem. Entradas novas vão no fim.

---

## 19/12/2026: nascimento do repo

**Contexto.** O Robert criou o repo `digitalrobertlima/compressor` para o Claude trabalhar. A ideia inicial: uma página web em que ele sobe um arquivo (exemplo: um PDF de 179 KB), escolhe um alvo de compressão (exemplo: 1 KB) e recebe o arquivo encolhido, pronto para ser gravado na blockchain do Bitcoin.

**Por que o projeto existe.** Gravar no Bitcoin é permanente e não depende de servidor nem de custodiante, alinhado com a filosofia dos outros projetos. Como cada byte custa satoshis, comprimir é o que torna isso viável.

**O que foi feito.**
- Pesquisa: regras atuais de dados no Bitcoin (Bitcoin Core v30 subiu o OP_RETURN padrão para 100 KB; inscrições continuam com desconto de 75% no witness), estado da arte de compressão de PDF (Brotli adotado pela PDF Association) e preço do BTC (≈ US$ 45 mil em meados de dezembro/2026).
- Experimento: PDF de texto de 22,5 KB → 9,4 KB sem perda (brotli) e 7,5 KB guardando só o texto. Script em `experimentos/`.
- Documentação: `README.md` e `docs/ESTRATEGIA.md`.

**Decisões.**
1. **Ser honesto com o alvo.** Compressão sem perda não garante tamanho nenhum (princípio da casa dos pombos). A página vai mostrar qual degrau chega no alvo e o que se perde, em vez de prometer milagre.
2. **Escada de compressão em 6 degraus**, do "idêntico byte a byte" até "só o hash".
3. **Tudo no navegador**, sem servidor.
4. **Inscrição (witness) é o caminho padrão** de gravação, por custar ~4x menos que OP_RETURN. OP_RETURN fica só para o hash de 32 bytes.
5. **Brotli é o algoritmo favorito** até que os testes com PDFs reais digam o contrário.
6. **A primeira versão não grava na blockchain**: gera o arquivo e mostra o custo. Assinar transação fica para depois.

**Próximo passo.** Medir com PDFs reais (começando pelo de 179 KB do Robert) e responder às perguntas em aberto da seção 6 da estratégia.

---

## 19/12/2026 (tarde): primeiro arquivo real, o cartaz da pesquisa

**Contexto.** O Robert testou o laboratório de inscrições do xBRL na testnet com o `cartaz.pdf` (181 KB). O "miniaturizador" (brotli direto) só levou a 124,3 KB, ~31 mil sats, ~R$ 82 na rede de verdade. Achou caro para um PDF. Disse que **quer guardar o arquivo íntegro**, que a meta é **guardar coisas**, e que ainda não sabe do que topa abrir mão. Pediu para documentar isso também.

**O que foi feito.**
- Raio-x do PDF: o grosso é o desenho da página 1 (texto, QR em vetor e uma textura de ~10 mil retângulos minúsculos), fontes e um emoji em bitmap.
- Teste de recompressão bit a bit com zlib padrão: falhou nos 5 maiores streams (o Chrome usa um zlib próprio).
- **Prova de conceito com preflate-rs** (`experimentos/preflate-poc/`): PDF → pacote → PDF de volta com **SHA-256 idêntico**. Pacote com brotli: **63.463 B** (metade dos 124 KB do laboratório).
- Testes com perda: virar imagem (55 KB, ruim e borrado), tirar a textura (não ajudou).
- Medição da "receita" (o HTML/CSS/JS que gera o cartaz no repo xBRL): 2,2 KB a 18,8 KB.
- Novo documento: `docs/INTEGRIDADE.md` (os 5 significados de "íntegro" e uma proposta de política).

**Decisões.**
1. "Íntegro" passa a ter 5 níveis com nome (A idêntico, B visual, C receita, D conteúdo, E prova).
2. **O nível A via preflate vira o caminho principal** para PDFs gerados no computador.
3. Uma política de guarda foi **proposta** (não decidida): hash para tudo, arquivo idêntico só para o que importa.
4. O PDF do cartaz **não foi** colocado no repo; só o hash dele está registrado.

**Pendências.** Licença LGPL do `cabac` (dependência do preflate), compilar para WebAssembly, testar com PDF escaneado/foto.

---

## 19/12/2026 (meio-dia): o que guardar, onde guardar, e a carteira imutável

**Contexto.** O Robert respondeu que quer guardar principalmente **coisas feitas no computador**: códigos, páginas web, ferramentas, PWAs e APKs. Gosta da ideia de IPFS e torrent, mas não sabe como direcionar. Logo depois trouxe o objetivo concreto: **gravar no Bitcoin uma carteira imutável**, que funcione "se todos os apps do mundo falharem", como o desenvolvedor que gravou um modelo de linguagem no Bitcoin.

**O que foi feito.**
- Pesquisa: IPFS só mantém o que alguém fixa (pinning); torrent só vive com quem semeia; torrent v2 usa SHA-256 por arquivo; Arweave cobra uma vez só; caso Brok (modelo de 8,2 MB em 65 inscrições, 14/12/2026).
- Medição no repo xBRL: código 6,1 MB → 1,43 MB; carteira PWA 1,1 MB → 277 KB; mídia quase não comprime.
- Medição de uma carteira de emergência mínima com bibliotecas auditadas (noble/scure): **31,7 KB** comprimida.
- Novos documentos: `docs/ARMAZENAMENTO.md` e `docs/CARTEIRA-IMUTAVEL.md`.

**Decisões (propostas, aguardando o Robert).**
1. Guardar em 3 camadas: Bitcoin como âncora/índice, IPFS + torrent como cópias, vários guardiões (PC, servidor Oracle, pinning gratuito).
2. No Bitcoin, gravar inteira só uma **carteira de emergência** (~40 KB, ~R$ 27), não a carteira completa (~R$ 182).
3. A carteira de emergência assina offline e entrega a transação por texto/QR para qualquer nó.

**Pendências.** Escolher a(s) rede(s) da carteira de emergência; decidir os guardiões; medir um APK real.

---

## 19/12/2026 (12h): a carteira de emergência ganha alvo — Bitcoin + BRLS

**Contexto.** O Robert decidiu que a carteira de emergência serve a **duas frentes: o Bitcoin e o BRLS**. Regra: **o saldo nunca pode parar**. Foco em manter o bitcoin e os reais seguros, explorando todas as possibilidades com o PC (fraquinho, mas vivo) e a Oracle. Reforçou que toda a jornada deve ficar documentada no repo.

**O que foi feito.**
- Leitura dos contratos do xBRL: o token **não tem** blacklist, pausa nem upgrade; só a Reserva e o Cofre emitem; ninguém queima saldo alheio. Existe `transferWithGas` (transferir sem POL).
- Leitura da carteira do xBRL: BIP-39 (português ou inglês), caminho `m/44'/60'/0'/0/0`.
- Lastro da Reserva: BRZ (Transfero), BRLA (Avenia), BRL1. São emitidos por empresas, então o resgate depende delas.
- Pesquisa de nós próprios: Bitcoin Core podado (~12–16 GB) e Floresta (<1 GB, <300 MB RAM) cabem; nó Polygon (32 GB RAM, 4 TB) não cabe.
- `docs/CARTEIRA-IMUTAVEL.md` ganhou: decisão, mapa de riscos, infraestrutura, requisitos e fases.

**Decisões.**
1. Carteira de emergência para **Bitcoin + BRLS**, compatível com as 12 palavras atuais.
2. Servidores (PC/Oracle) **nunca** guardam chaves: só observam e transmitem.
3. Tudo começa na **testnet**; a gravação final no Bitcoin só com aprovação explícita.

**Pendências.** Conferir se os contratos de BRZ/BRLA/BRL1 têm função de congelar; medir disco livre do PC e da Oracle; saber o idioma das 12 palavras atuais.

---

## 19/12/2026 (12h11): Oracle adiada e o retrato das chaves atuais

**Contexto.** O Robert pediu para **não mexer no disco da Oracle**: ela já está no gargalo. Fica para o futuro. Também passou os formatos de frase que a carteira de emergência precisa abrir (12 e 24 palavras, português e inglês).

**O que foi feito.**
- Teste: a biblioteca `@scure/bip39` valida e gera a semente das 4 combinações (12/24 × PT/EN); a lista em português não tem acentos.
- `CARTEIRA-IMUTAVEL.md` e `ARMAZENAMENTO.md` atualizados: Oracle marcada como adiada em todo lugar.

**Decisões.**
1. **Oracle fora do plano por enquanto** (nem nó Bitcoin, nem guardião IPFS/torrent).
2. Nó próprio, por ora, **só no PC** (Floresta, menos de 1 GB).
3. A carteira de emergência passa a ter que: abrir frases de 12 e 24 palavras em PT e EN, detectar o idioma sozinha, mostrar os endereços de **todos os caminhos comuns** (Bitcoin 1/3/bc1q/bc1p e Polygon nos dois padrões de EVM) e aceitar senha extra (passphrase).
4. **Regra de segurança:** as palavras **nunca** são digitadas em chat, site ou computador ligado à internet. Os testes do projeto usam só frases de teste públicas.

**Pendências.** Disco livre do PC.

---

## 19/12/2026 (12h14): disco do PC, senha extra e uma correção de segurança

**Contexto.** O Robert mostrou o disco do PC: **75,9 GB livres de 118 GB**. Ficou definido que a carteira de emergência precisa suportar **senha extra (passphrase)**.

**Correção de segurança.** O repositório é **público**, e uma versão anterior deste diário trazia detalhes pessoais de segurança. Isso foi um erro: é informação útil para golpistas e ladrões. O texto foi trocado por requisitos genéricos, e, com aprovação do Robert, **o histórico do Git foi reescrito** para apagar as versões antigas. Regra criada: **nada sobre como/onde as chaves são guardadas entra no repositório.**

**Decisões.**
1. Floresta no PC: **cabe com folga** (precisa de menos de 1 GB; a primeira sincronização baixa a blockchain pela internet).
2. Senha extra: **obrigatória** na carteira de emergência, com aviso de que qualquer diferença (maiúscula, espaço, acento) abre outra carteira, vazia.
3. Novo requisito: **modo "conferir backup"**, offline, para testar uma cópia de backup antes de precisar dela.

---

## 19/12/2026 (noite): licença do preflate e nascimento da carteira-sos

**Contexto.** O Robert pediu para resolver as pendências de licença ("não podemos usar nada que prejudique nossa MIT") e criou o repositório [`carteira-sos`](https://github.com/digitalrobertlima/carteira-sos) para a carteira de emergência.

**O que foi feito.**
- Licença do preflate: confirmado que o `cabac` (LGPL-3.0-or-later) é dependência obrigatória do `preflate-rs`. Encontrado o fork `zthaw-preflate` (Apache-2.0, sem cabac), mas ele é de um terceiro desconhecido; a compilação foi bloqueada pelas regras de segurança do ambiente, então ele não foi testado.
- A carteira de emergência passou a viver no repositório próprio `carteira-sos`; a versão 0.1 (só leitura) foi construída e testada lá. O diário dela fica em `carteira-sos/docs/DIARIO.md`.

**Decisões.**
1. **LGPL descartado** no compressor. Caminho recomendado: fork próprio do `preflate-rs` trocando o codificador `cabac` por um simples (Apache-2.0 + MIT).
2. `zthaw-preflate` só depois de auditoria do código.
