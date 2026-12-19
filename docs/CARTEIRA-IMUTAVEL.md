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

## 5. Perguntas em aberto

1. A carteira de emergência deve servir para **Polygon/xBRL**, para **Bitcoin**, ou para os dois?
2. A ideia da carteira de emergência (em vez da completa) faz sentido para você?
3. Antes de ir para a rede real, gravamos primeiro na **testnet** pelo seu laboratório, certo?
