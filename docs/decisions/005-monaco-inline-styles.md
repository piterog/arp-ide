# ADR 005 — Estilos dinâmicos do Monaco na CSP

**Status**: Aprovada pelo proprietário na conversa de 2026-12-07: “ok faça”. Aplicada e release
recompilado; estilos dinâmicos e bloqueio de scripts confirmados no teste nativo. O proprietário
confirmou a renderização correta ao reabrir `manual.txt` (“Sim perfeito”). O smoke automático
ampliado permanece parcial.
**Data**: 2026-12-07

## Problema e evidência

Durante T018, o proprietário confirmou que Ctrl+Z/Ctrl+Shift+Z/Ctrl+S funcionam no editor,
mas mostrou caracteres colados desenhados sobre a primeira linha. O arquivo de demonstração
salvo contém `世界 🙂` na linha posterior, com UTF-8/BOM/CRLF preservados.

A reprodução no WebKitGTK 2.54.3, com frontend compilado em produção e IPC fictício, comparou
a CSP atual com uma variante limitada a estilos. A CSP atual bloqueou 47 atributos e dois
elementos de estilo: a sétima linha tem `style="top:114px"`, porém `computedTop=0px`, sobrepondo
a primeira. A variante permitiu o posicionamento em 114 px, sem violações de estilo. Scripts
inline foram bloqueados em ambos os casos. Texto do modelo e save simulado ficaram idênticos.
Ver [resultados e imagens](../poc/evidence/editor-layout.md).

## Decisão aprovada

- Em `app.security.csp` e `app.security.devCsp`, substituir somente
  `style-src 'self'` por `style-src 'self' 'unsafe-inline'`.
- Manter scripts locais, bloqueio de eval, fontes/workers locais, limites de conexão, proibição
  de frames/objects/base externos e capabilities atuais. Não ativar assets arbitrários nem
  conteúdo remoto. Não desabilitar a modificação automática de CSP pelo Tauri.
- Ajustar o teste IPC que proibia a expressão em toda a CSP: conferir explicitamente a exceção
  somente em `style-src` e continuar proibindo a expressão em todas as outras diretivas,
  incluindo `script-src`. O teste de layout também verifica bloqueio efetivo de script inline.
- Aplicar o [patch revisável](../poc/evidence/monaco-inline-styles.patch),
  executar testes Rust/qualidade, recompilar e repetir o caso no release Tauri. A aprovação
  desta alteração não representa aceite da PoC ou autorização para avançar a fundação.

## Alternativas e risco

Manter a política atual deixa o conteúdo visualmente ilegível após inserir novas linhas. Trocar
o editor ou manter um fork para converter estilos implicaria mudar escopo/dependências. O
Monaco instalado cria estilos e atributos em runtime, sem suporte próprio a nonce nesse ponto;
hashes estáticos não representam o posicionamento variável das linhas. Um hook global de DOM
ou reescrita de internals seria uma nova abstração para contornar o componente.

A exceção permite CSS inline na WebView. Uma eventual injeção de HTML poderia alterar a
aparência/ocultar elementos; por isso o conteúdo de arquivos/diffs permanece texto escapado e
conteúdo remoto não é admitido. A alteração não autoriza JavaScript inline, eval, novos domínios
ou novos comandos IPC. Esses limites reduzem o alcance da mudança, sem equivaler a garantia
absoluta de segurança. A exceção é global à WebView porque a CSP não permite restringi-la ao
subelemento do Monaco.

## Fontes e validação

- [Monaco: incompatibilidade de estilos inline com CSP restrita](https://github.com/microsoft/monaco-editor/issues/271).
- [Tauri: política CSP específica à aplicação](https://v2.tauri.app/security/csp/).
- [MDN: distinção entre estilos inline e alterações de propriedades CSS por JavaScript](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Content-Security-Policy/style-src).

Dois casos comparativos passaram no navegador comum; o primeiro registra o defeito esperado
da política atual e o segundo verifica a variante. Isso não é aceite do comportamento atual.
Nenhuma configuração nativa foi alterada para produzir a comparação. A confirmação no Tauri
com a política aprovada passou para posição/tema e bloqueio de scripts; o smoke ampliado de
colagem ainda não concluiu (ver evidência). IME real e outras plataformas não foram validados.
Não há nova dependência ou alteração de arquitetura.
