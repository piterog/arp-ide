# ADR 024 · Busca interna com as bibliotecas do ripgrep

**Aprovada pelo proprietário em 18/12/2026.**

## Contexto

A busca no projeto e a abertura de arquivo pelo nome executam o `rg` do sistema. O ripgrep não vem instalado no Fedora, e a busca falha com "ripgrep não está disponível". O proprietário quer uma solução interna, sem pacote ou instalação no sistema ([ponto 2 da spec 005](../../specs/005-confianca-busca-git-arvore/spec.md)). O ponto 4 também precisa saber o que o `.gitignore` ignora.

## Decisão proposta

Trocar o processo `rg` pelas crates `ignore` (0.4.35, MIT ou Unlicense, a mesma que o ripgrep usa para percorrer pastas e aplicar regras de ignorados) e `regex` (1.13.2, já presente no `Cargo.lock` como dependência indireta e mesmo motor de regex do ripgrep). As duas são fixadas com `=` no `Cargo.toml`.

O percurso parte do descritor fixado da raiz, sem seguir links, sem atravessar outro sistema de arquivos e sem ler regras fora do projeto nem globais. Ele respeita `.gitignore`, `.ignore` e `.git/info/exclude` e pula ocultos, como o `rg` fazia. O percurso só entrega nomes: cada arquivo é aberto pelo descritor do workspace, com `openat2` `BENEATH` e `NO_SYMLINKS`. Ficam mantidos o limite de tamanho por arquivo, de resultados e de fila, o prazo, o cancelamento e o limite de 10 MiB na regex. Arquivos com byte nulo ou fora de UTF-8 são pulados. A árvore usa o mesmo percurso, restrito aos ancestrais da pasta listada, para marcar entradas ignoradas, inclusive em modo restrito.

Sai a variável `ARP_RIPGREP` e a execução de processo pela busca.

## Alternativas e consequências

Exigir `dnf install ripgrep` contraria o pedido. Usar o `rg` do VS Code dependeria de outro aplicativo. Implementar regras de `.gitignore` por conta própria erraria casos de borda. Usar `git check-ignore` exigiria confiança e processo externo.

O binário cresce algumas centenas de KiB, com `ignore`, `globset` e dependências de concorrência entre as dependências indiretas. A busca deixa de criar processos. A regex do Rust tem tempo linear, como no `rg`. A semântica de busca é a mesma, porque é a mesma biblioteca.

## Evidências e aceite

Regressões sem `rg` no sistema: literal, regex, regex inválida, extensões, exclusões, ignorados, ocultos, binário, arquivo acima do limite, link para fora, cancelamento e prazo. Tempo da busca na demonstração comparado ao da 003.
