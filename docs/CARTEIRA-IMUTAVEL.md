# Carteira imutável gravada no Bitcoin

> Criado em 19/12/2026. Pedido do Robert: "gravar uma wallet imutável na blockchain que funcione caso todos os apps do mundo falhem", inspirado no caso do modelo de linguagem gravado no Bitcoin.

---

## 1. O caso que inspirou: o modelo "Brok" (dezembro/2026)

Um desenvolvedor (@tetsuoai) gravou no Bitcoin um modelo de linguagem chamado **Brok**: 15,7 milhões de parâmetros, comprimido em **8,2 MB** e dividido em **65 inscrições**, com pesos, tokenizador, código de treino e textos de origem, tudo na blockchain. A ideia é a mesma do Robert: qualquer pessoa consegue rodar o modelo sem depender de servidor nem de empresa.

Lição útil para nós: **coisa grande se divide em várias inscrições** que se juntam depois (as inscrições "recursivas" do Ordinals permitem que uma inscrição carregue outras).

---

## 2. A pergunta dura: o que exatamente sobrevive "se todos os apps falharem"?

Uma carteira faz 4 coisas. Só algumas dependem só dela:

| Função | Precisa de internet/nó? | Sobrevive só com o código gravado? |
|---|---|---|
| Criar as 12 palavras (semente) e as chaves | Não | ✅ Sim |
| Mostrar o endereço para receber | Não | ✅ Sim |
| **Assinar** uma transação | Não | ✅ Sim |
| Ver saldo e **transmitir** a transação | **Sim**, precisa falar com um nó da rede | ❌ Não. Precisa de um nó (seu ou de alguém) |

**Conclusão:** o código gravado no Bitcoin é a "caneta" que assina o cheque. O "correio" que entrega o cheque (o nó) precisa existir em algum lugar. O desenho mais robusto é: **assinar offline e entregar a transação assinada (como texto ou QR code) para qualquer nó que estiver de pé**. Qualquer um serve, porque uma transação assinada não pode ser alterada por quem a entrega.

### Outros cuidados

1. **Imutável significa que o bug também é eterno.** Não dá para corrigir depois. Então a carteira gravada precisa ser **pequena e auditável**, e cada versão nova vira uma inscrição nova (a antiga continua lá).
2. **Abrir a inscrição também precisa sobreviver.** Hoje se vê uma inscrição por sites como o ordinals.com, que são... servidores. O plano B é um mini-programa (que caiba numa folha impressa) que tira a inscrição de dentro de uma transação crua de qualquer nó Bitcoin.
3. **A carteira do xBRL é para a Polygon.** O código ficaria no Bitcoin, mas o dinheiro está na Polygon. Se a Polygon parar, a carteira não salva o saldo. Ela só garante que você **sempre** consegue gerar suas chaves e assinar.

---

## 3. Medições: quanto custaria gravar

| Opção | O que tem | Comprimido (brotli) | Custo a 1 sat/vB* |
|---|---|---|---|
| Carteira do xBRL inteira (sem ícones) | Tudo, incluindo ethers.js (506 KB) e o app de 311 KB | 277 KB | ~69 mil sats ≈ **R$ 182** |
| Carteira do xBRL sem ethers.js | Só o código próprio | 145 KB | ~37 mil sats ≈ R$ 96 |
| **Carteira de emergência (núcleo medido)** | Bibliotecas auditadas `@noble/curves` (secp256k1), `@noble/hashes` (keccak), `@scure/bip39` (com a lista de palavras em português) e `@scure/bip32` | **31,7 KB** | ~8,2 mil sats ≈ **R$ 21** |
| Carteira de emergência completa (estimativa) | Núcleo + montar transação + tela + QR | ~40 KB | ~10 mil sats ≈ R$ 27 |

\* Cotação do laboratório do xBRL (≈ R$ 0,0026 por sat). A 10 sat/vB, multiplique por 10.

---

## 4. Proposta: "Carteira de emergência" (não a carteira completa)

Uma página HTML única, de ~40 KB, gravada no Bitcoin, que faz **só o essencial**:

1. Recebe as 12 palavras (ou cria novas).
2. Mostra os endereços (EVM/Polygon e, se quisermos, Bitcoin).
3. Monta e **assina** uma transferência, sem internet.
4. Mostra a transação assinada como **texto e QR code**, para colar em qualquer nó ou explorador que estiver funcionando.

Por que essa e não a completa:
- É **7x mais barata**.
- É **pequena o bastante para ser auditada** por qualquer pessoa (importante, já que ela é eterna e mexe com dinheiro).
- Tem **menos peças que podem quebrar** com o tempo (nada de RPC, gas tank, escrow etc. embutidos).
- A carteira completa continua existindo normalmente no GitHub Pages / IPFS. A de emergência é o "extintor de incêndio".

---

## 5. Decisão de 19/12/2026

O Robert decidiu: **carteira de emergência para 2 frentes, o Bitcoin e o BRLS (xBRL)**. Regra do projeto: **"o saldo nunca pode parar"**. O foco é manter o bitcoin e os reais seguros, explorando todas as possibilidades com o que temos: o PC (fraquinho, mas vivo) e o servidor Oracle.

---

## 6. Mapa de riscos: o que pode fazer o saldo parar

### 6.1 Bitcoin

| Risco | O que acontece | Defesa |
|---|---|---|
| Apps, sites e lojas de app somem | Não dá para abrir a carteira | **Carteira de emergência gravada no Bitcoin** + 12 palavras guardadas |
| Exploradores públicos caem (mempool.space etc.) | Não dá para ver saldo nem transmitir | **Nó próprio**: Floresta no PC e Bitcoin Core podado na Oracle (ver seção 7) |
| Internet local cai | Não dá para transmitir daqui | A transação é assinada offline e sai como texto/QR, então dá para levar até qualquer lugar com internet |
| **Perder as 12 palavras** | **Perde tudo, para sempre** | Backup físico (papel ou metal) em 2 lugares diferentes. Este é o risco **mais provável** de todos |

Enquanto a rede Bitcoin existir e você tiver as 12 palavras, o saldo **não para**.

### 6.2 BRLS (xBRL na Polygon)

| Risco | O que acontece | Defesa |
|---|---|---|
| Alguém congelar o saldo | **Não é possível.** Conferido no código (`contracts/src/xBRL.sol`): sem blacklist, sem pausa, sem proxy/upgrade, e ninguém queima saldo alheio | Já resolvido no contrato |
| Sem POL para pagar o gás | Não dá para transferir | O xBRL tem `transferWithGas`: você **assina** um pedido offline e qualquer pessoa com POL envia, recebendo a taxa em xBRL. A carteira de emergência precisa saber assinar esse pedido |
| Os RPCs públicos caem | Não dá para ver saldo nem transmitir | Carteira com **lista de vários RPCs** + campo para colar qualquer RPC + transação assinada exportável |
| **A rede Polygon inteira para** | **Saldo parado até a rede voltar.** Nenhuma carteira resolve isso | Risco aceito ou mitigado no projeto xBRL (ex.: versão em outra rede). **Não dá para rodar um nó Polygon próprio**: a Polygon pede 32 GB de RAM e 4 TB de disco no mínimo |
| **O lastro (BRZ, BRLA, BRL1) é emitido por empresas** | O BRLS circula livre, mas o resgate em reais depende dessas empresas e dos contratos delas | A carteira não resolve. Precisa ser tratado no projeto xBRL (diversificar lastro, o CofreCripto com lastro cripto já ajuda). **Pendência: conferir no contrato de cada lastro se ele tem função de congelar** |

Resumo honesto: o **contrato do BRLS** não para; o que pode parar é a **rede Polygon** e o **resgate do lastro**.

---

## 7. Infraestrutura própria: o que cabe no PC e na Oracle

| Peça | Onde | Requisitos (pesquisa 2026) | Cabe? |
|---|---|---|---|
| **Floresta** (nó Bitcoin com Utreexo, criado pela Vinteum, ONG brasileira) | PC fraquinho | Menos de 1 GB de disco e menos de 300 MB de RAM; valida tudo como um nó completo; tem servidor Electrum embutido | ✅ (confirmar disco livre do PC) |
| **Bitcoin Core podado** (`prune=550`) | Oracle | ~12–16 GB de disco, 2–4 GB de RAM; 12–72 h para sincronizar; ~200 GB de download na primeira vez | ✅ (confirmar disco livre na Oracle) |
| Nó Polygon completo | — | 32 GB de RAM, 8 núcleos, 4 TB de disco no mínimo | ❌ Não cabe em nenhum dos dois |
| IPFS + torrent (guardiões dos arquivos) | PC e Oracle | Leve | ✅ |

**Regra de ouro:** os servidores **nunca** guardam as chaves. Eles só olham (modo "somente leitura") e transmitem transações já assinadas.

---

## 8. Requisitos da carteira de emergência

1. **Compatível com as chaves que já existem.** A carteira do xBRL usa o padrão BIP-39 (12 palavras em português ou inglês) e o caminho `m/44'/60'/0'/0/0`. A de emergência precisa gerar **exatamente** os mesmos endereços (vai ser testado com vetores de teste).
2. **Bitcoin:** endereços padrão (bc1q e bc1p, Taproot), para as mesmas 12 palavras funcionarem também em carteiras conhecidas (Sparrow, Electrum etc.). Atenção: muitas carteiras Bitcoin só aceitam palavras **em inglês**.
3. **Assinar sem internet:** transferência de BTC, transferência de BRLS e o pedido `transferWithGas` (sem POL).
4. **Transmitir por qualquer caminho:** nó próprio (Floresta/Core), RPCs públicos, ou exportar texto/QR.
5. **Um arquivo HTML só**, ~40 KB comprimido, bibliotecas auditadas (`@noble`/`@scure`), código legível.

---

## 9. Fases

| Fase | O quê | Rede |
|---|---|---|
| 0 | Documentação e pesquisa (este documento) | — |
| 1 | Carteira de emergência v0 em HTML único, testada **desconectada da internet** | Testnet (Bitcoin signet/testnet e Polygon Amoy) |
| 2 | Vetores de teste: mesmas palavras → mesmos endereços que a carteira do xBRL e que carteiras Bitcoin conhecidas | — |
| 3 | Gravar a v0 como inscrição pelo laboratório do xBRL | Testnet |
| 4 | Nós próprios: Floresta no PC, Bitcoin Core podado na Oracle | Mainnet (somente leitura) |
| 5 | Gravar a versão final no Bitcoin de verdade (**só com aprovação explícita do Robert**) | Mainnet |

---

## 10. Perguntas em aberto

1. Quanto disco livre tem o PC e a Oracle? (Define onde roda cada nó.)
2. Hoje suas 12 palavras estão em português ou em inglês?
3. Você já tem um backup físico das 12 palavras (papel/metal) guardado fora de casa?
