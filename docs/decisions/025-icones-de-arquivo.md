# ADR 025 · Ícones de arquivo do Material Icon Theme

**Aprovada pelo proprietário em 18/12/2026.**

## Contexto

O [ponto 4 da spec 005](../../specs/005-confianca-busca-git-arvore/spec.md) pede ícones por tipo de arquivo na árvore. O proprietário escolheu o Material Icon Theme, tema de ícones popular no VS Code, distribuído sob licença MIT.

## Decisão proposta

Copiar só os SVGs usados, cerca de 30, do pacote npm `material-icon-theme` 5.41.0, baixado uma vez e conferido. Os arquivos ficam em `src/assets/file-icons/`, com o texto da licença MIT e a origem em `src/assets/file-icons/LICENSE`. Não é uma dependência npm: os arquivos ficam versionados no repositório.

Cada SVG é revisado antes de entrar: sem `script`, `foreignObject`, eventos ou referências externas. Na árvore, os ícones são exibidos por `<img>`, que não executa scripts. Um mapa tipado em `src/modules/explorer/fileIcons.ts` associa nome e extensão ao ícone, com um ícone padrão. Os ícones são decorativos, com `alt=""`, porque o nome do arquivo já é anunciado.

## Alternativas e consequências

Desenhar ícones próprios evitaria licença de terceiros, mas teria menos variedade. Instalar o tema como dependência traria cerca de 1 700 KiB e milhares de arquivos não usados.

A licença MIT exige manter o aviso de copyright, e o `LICENSE` da pasta cumpre isso. Atualizar os ícones é manual. A barra do Git usa ícones próprios, desenhados como os demais da interface, sem arte do GitKraken.

## Evidências e aceite

Inspeção dos SVGs copiados, captura da árvore em demonstração e Vitest do mapa de ícones.
