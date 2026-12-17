# 003 · Estudo da marca do ArP

Proposta visual aprovada pelo proprietário em 17/12/2026. A [arte vetorial](003-arpia.svg) interpreta a arpia como harpia brasileira de perfil. A crista bifurcada e o bico curvo formam a silhueta. O contorno passa do ciano ao violeta. A borda azul-escura separa a figura de fundos claros e o olho verde permanece sobre uma faixa escura.

![Comparação da harpia neon do ArP em dois fundos nas quatro dimensões](003-arpia-prova.png)

A prancha usa ImageMagick com librsvg e reamostragem de 512 px para 16, 32, 64 e 128 px. Os fundos são #101525 e #f3f6fa. A palavra ArP ao lado mostra uma composição possível da interface e fica fora do arquivo do ícone.

| Critério | Inspeção da proposta |
| --- | --- |
| 16 px | A crista, o perfil e o bico ainda se distinguem. O olho e as plumas internas perdem detalhe. |
| 32 px | Conferir olho, bico e separação das penas em ambos os fundos. Visíveis na prancha. |
| 64 e 128 px | Conferir pontas da crista e contorno sem recorte. Há margem transparente ao redor da silhueta. |
| Offline e acessibilidade | SVG estático com título, gradientes locais, sem scripts, fontes ou ativos externos. Conferir o nome acessível nas superfícies reais após integração. |

Na integração de 17/12, o SVG em `src/assets/arpia.svg` coincide com a proposta aprovada. O PNG derivado é RGBA de 128 × 128. O instalador foi executado em HOME e diretórios XDG descartáveis no Fedora. A validação do arquivo desktop e sua leitura por GIO confirmaram o nome ArP — Artisan PHP e o caminho do ícone. A abertura pelo atalho desse perfil carregou o mesmo SVG nas boas-vindas (58 px) e em Sobre (52 px), com nome acessível ArP e versão 0.1.0. A prova de 16–128 px acima complementa a inspeção do recurso do lançador. O teste automatizado verificou a entrada desktop via GIO sem abrir a grade de aplicativos do GNOME.

## Reverificação na entrega · 17/12/2026

`src/assets/arpia.svg` e `docs/evidence/003-arpia.svg` têm o mesmo SHA-256 (`6c1e8ee7…`). `src-tauri/icons/icon.png` é PNG RGBA de 128 × 128, referenciado por `src-tauri/tauri.conf.json` e `scripts/install-local.sh`. O instalador rodou em HOME e `XDG_DATA_HOME` descartáveis: `desktop-file-validate` aprovou a entrada, o GIO leu o nome ArP — Artisan PHP, o ícone `src-tauri/icons/icon.png` e o comando `arpi`, que aponta para a release. Na release 003, `tests/desktop/launch.spec.ts` confirmou a mesma marca carregada com nome acessível ArP nas boas-vindas (58 px) e em Sobre (52 px), a versão 0.1.0 do `tauri.conf.json` e o foco devolvido ao botão Sobre após Esc. A grade de aplicativos do GNOME não foi aberta.
