# Reprodução de sobreposição no Monaco — T018

Data: 2026-12-07. O proprietário abriu `manual.txt`, confirmou que os atalhos funcionaram e
mostrou a colagem de `世界 🙂` desenhada sobre a primeira linha. A leitura dos bytes no diretório
de demonstração encontrou esse texto no final do arquivo, em UTF-8 com BOM e CRLF. O problema
visual não foi tratado como perda de conteúdo.

## Comparação anterior à aprovação, sem alterar a configuração nativa

```bash
npx vite build --config tests/browser/vite.config.ts
ARP_BROWSER_LAYOUT=1 npx wdio run tests/browser/wdio.conf.ts
```

Exit 0, **dois casos comparativos passaram** no MiniBrowser/WebKitGTK 2.54.3. Frontend compilado
em produção, clipboard sintético, IPC de arquivos fictício, sem privilégios nativos. O preview
aplica a política de estilos de cada caso por header HTTP; `connect-src` usa somente a origem
local da fixture, pois não há IPC nativo. Os outros limites seguem a CSP do projeto.

O primeiro caso verifica a reprodução do defeito esperado sob a política anterior,
`style-src 'self'`; isso não aprova a renderização defeituosa. O segundo verifica
`style-src 'self' 'unsafe-inline'` como candidata.
Em ambos, o modelo e o texto enviado ao save fictício permaneceram iguais, e um `<script>`
inline de teste foi bloqueado. O teste não executa código nem envia dados de projetos reais.

| Observação | Política restrita anterior | Variante candidata |
| --- | --- | --- |
| Violações de `style-src-attr` | 47 | 0 |
| Violações de `style-src-elem` | 2 | 0 |
| Linha Unicode: atributo `top` | 114 px | 114 px |
| Linha Unicode: `top` computado | 0 px | 114 px |
| Posição da linha Unicode vs. primeira | Sobrepostas | Separadas por 114 px |
| Texto enviado ao save | Íntegro | Íntegro |
| Tentativa de script inline | Bloqueada | Bloqueada |

Resultados completos: [restrita](editor-layout-restricted.json), [candidata](editor-layout-candidate.json).
Imagens do editor da fixture, sem conteúdo pessoal do desktop:

![Política atual: linhas sobrepostas](editor-layout-restricted.png)

![Variante candidata: linhas posicionadas](editor-layout-candidate.png)

## Causa e proposta revisável

O Monaco instalado gera HTML com atributos de posição e folhas de estilo em runtime. A política
atual rejeita esses estilos. Elementos criados depois da edição ficam com `top=0`, coerente com
a captura do proprietário. A [issue oficial do Monaco](https://github.com/microsoft/monaco-editor/issues/271)
documenta essa incompatibilidade; a [documentação CSP](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Content-Security-Policy/style-src)
distingue atributos/elementos inline de atribuições diretas via CSSOM.

A [ADR 005](../../decisions/005-monaco-inline-styles.md), aprovada pelo proprietário em
2026-12-07 (“ok faça”), libera CSS inline em
`style-src` para produção/desenvolvimento, mantendo scripts locais e todos os outros limites.
O [patch](monaco-inline-styles.patch) inclui a mudança de configuração e o ajuste do teste IPC
para assegurar que a exceção exista somente na diretiva de estilos. `git apply --check` passou;
a configuração JSON candidata foi validada e o arquivo Rust candidato passou pelo rustfmt.
**O patch foi aplicado após a aprovação e o release foi recompilado. A política de estilos foi
confirmada no Tauri; a repetição completa da colagem no Monaco ainda não concluiu.**

## Verificação da política no release nativo

O release foi recompilado com Cargo offline. `npx wdio run tests/desktop/wdio.conf.ts --spec
tests/desktop/security.spec.ts` passou com três testes: cofre status-only, aplicação de estilos
dinâmicos com scripts bloqueados e recusa do cofre pela ACL da janela secundária. O
[resultado da política nativa](native-style-policy.json) contém deslocamento de **114 px**,
cor de tema `rgb(17, 34, 51)`, zero violações de estilos e uma violação esperada de script inline.

A primeira repetição ampliada de `poc.spec.ts` abriu o arquivo, colou e salvou por Ctrl+S, mas
terminou com exit 1 na asserção que procurava duas linhas simultaneamente no DOM (`both edited
lines must be visible to verify positioning`). Não foi contada como smoke aprovado. O teste foi
ajustado para conferir a posição declarada/computada da própria linha colada, evitando depender
de outra linha visível ou da representação de espaços do DOM. JSON e imagem agora são gravados
antes das asserções, para preservar diagnóstico mesmo em falha. A nova execução está em andamento.

A rodada seguinte terminou com exit 1 antes de montar o editor, aguardando o sentinela de
`src/demo.php`; a fixture correspondente continuou sem edição. A causa da abertura não foi
inferida a partir do timeout. Foi adicionado log somente dos status da interface, sem conteúdo
de editor, para diagnosticar a nova tentativa com seleção nativa.

A nova tentativa abriu um editor, mas não encontrou o sentinela da fixture esperada. O diagnóstico
informou `editorPresent=true` e status `Arquivo aberto.`; o teste interrompeu antes de editar
(exit 1). Não foram registrados buffers de uma pasta inesperada. O fluxo completo ampliado
permanece sem aprovação; a confirmação visual seguirá na janela atualizada com o arquivo manual.
O release validado tem SHA-256
`700022c441b201b38b4415411f42890257cb012499189e9e07ec2579550de30b`.

Os dados do usuário continuam na janela manual/arquivo descartável. A janela antiga foi mantida
aberta e foi solicitado salvar/fechar antes de testar a versão nova. Após aplicar o patch,
passaram seis testes IPC, Clippy e checks frontend (31 testes, 1 todo), além do build e dos
testes nativos de política/ACL/cofre. Confirmação visual no editor atualizado, IME específico,
arquivo grande, conflito externo
e recuperação após crash continuam pendentes.

A janela antiga posteriormente encerrou com exit 0. `manual.txt` tinha 68 bytes, BOM/CRLF
preservados e SHA-256 `1b5836532257dad60b8f190777e6db99d208058d362f3316101269552df798c1`;
não havia snapshot não salvo. O release corrigido foi reaberto com o mesmo perfil privado para
o proprietário conferir o arquivo e repetir a colagem visualmente.

Na janela reaberta, o proprietário confirmou “Sim perfeito” ao conferir `世界 🙂` na linha
correta. A validação visual manual da correção foi concluída. As falhas do smoke automático
ampliado permanecem documentadas e não foram convertidas em aprovação automática. A sequência
de T018 prossegue com conflito externo, diff e recuperação em arquivos separados.
