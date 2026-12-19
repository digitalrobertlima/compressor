# compressor

> Página web que pega um arquivo (ex.: um PDF de 179 KB), recebe um **alvo de tamanho** (ex.: 1 KB) e encolhe o arquivo o máximo possível para ele caber, barato, **dentro da blockchain do Bitcoin**.

## Por que este repositório existe

Gravar dados no Bitcoin (inscrição Ordinals ou `OP_RETURN`) é **permanente, sem servidor e sem custodiante**: depois de minerado, o arquivo vive em milhares de nós no mundo inteiro, 24/7, e ninguém consegue apagar. É a mesma filosofia dos outros projetos do Robert: nada de servidor ligado 24h como ponto de falha.

O problema é que **cada byte custa satoshis**. Por isso, quanto menor o arquivo, mais barato fica eternizá-lo. Este repo nasce para responder, com números reais, a duas perguntas:

1. **Até onde dá para encolher um arquivo** (sem perder nada, e perdendo algo de propósito)?
2. **Quanto custa** gravar o resultado no Bitcoin?

## O que vai ser construído

Uma página web **100% no navegador** (sem servidor, sem upload para lugar nenhum):

1. Você arrasta o arquivo.
2. Escolhe o alvo (ex.: 1 KB).
3. A página tenta, em ordem, cada "degrau" da [escada de compressão](docs/ESTRATEGIA.md#a-escada-de-compressão), do que não perde nada até o que perde mais.
4. Ela mostra, **com honestidade**, qual degrau chega no alvo, o que se perdeu e quanto custaria gravar no Bitcoin.
5. Ela também gera o **decodificador**: sem ele, ninguém transforma os bytes gravados de volta em documento.

## Documentação

| Arquivo | O que tem |
|---|---|
| [docs/ESTRATEGIA.md](docs/ESTRATEGIA.md) | A estratégia completa: limites da física da informação, a escada de compressão, custos no Bitcoin e a arquitetura |
| [docs/INTEGRIDADE.md](docs/INTEGRIDADE.md) | O que significa guardar "íntegro", do que dá para abrir mão, e o estudo de caso do cartaz (181 KB → 63 KB idêntico) |
| [docs/ARMAZENAMENTO.md](docs/ARMAZENAMENTO.md) | Onde guardar: Bitcoin como âncora, IPFS e torrent como cópias, e quem fica guardando |
| [docs/CARTEIRA-IMUTAVEL.md](docs/CARTEIRA-IMUTAVEL.md) | Proposta de uma carteira de emergência gravada no Bitcoin (~40 KB) |
| [docs/DIARIO.md](docs/DIARIO.md) | Diário de bordo: o que foi feito e decidido, dia a dia |
| [experimentos/](experimentos/) | Scripts das medições reais citadas na documentação |

## Status

Fase 0: documentação e pesquisa. Ainda não há código da página, mas já existe uma prova de conceito que comprime o PDF real do cartaz de 181 KB para 63 KB e devolve o arquivo idêntico (mesmo SHA-256).

## Licença

MIT. Veja [LICENSE](LICENSE).
