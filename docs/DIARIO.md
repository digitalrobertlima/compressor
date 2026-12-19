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
