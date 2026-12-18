# ADR 023 · Confiança lembrada por pasta

**Aprovada pelo proprietário em 18/12/2026.** Substitui, só quanto à confiança, a regra "não restaurar confiança" da [ADR 016](016-private-session.md).

## Contexto

Pelo [ponto 1 da spec 005](../../specs/005-confianca-busca-git-arvore/spec.md), o modal de confiança da 004 aparece a cada abertura, mesmo em pastas que o proprietário já confiou. Isso cansa e leva a confiar sem ler.

## Decisão proposta

Ao confiar, o Rust grava `trust-<sha256>.json` nos dados privados do ArP, pelos mesmos auxiliares da ADR 016: diretório 0700, arquivo 0600 de dono único, escrita atômica e caminho percorrido por descritores, nunca dentro do projeto. O nome é o hash de `arp-trust`, do dispositivo, do inode e do caminho canônico da raiz. O conteúdo traz só versão e data. O caminho não fica em texto claro.

Ao abrir uma pasta, pelo seletor ou pela linha de comando, o Rust aplica a confiança se o registro existir e for válido. Revogar apaga o registro. **Agora não** não grava nada. Registro inválido, com dono, modo ou vínculos errados, é ignorado e a pasta abre restrita. A WebView não envia caminho nem decide a confiança por conta própria.

## Alternativas e consequências

Manter a pergunta a cada abertura protege mais, mas é o incômodo relatado. Guardar só o caminho, como outros editores, confiaria numa pasta recriada no mesmo lugar. Guardar só o inode confiaria numa pasta movida para outro lugar e permitiria reaproveitamento de inode.

Uma pasta confiável que receba conteúdo novo, por pull ou cópia, continua confiável até ser revogada. Processos da mesma conta podem criar registros, mas já poderiam alterar o projeto ou o próprio ArP. Renomear ou mover a pasta volta a perguntar.

## Evidências e aceite

Regressões Rust: lembrar, revogar, pasta renomeada, pasta removida e recriada, registro com modo, dono ou conteúdo inválido. Cenário desktop: confiar, fechar, reabrir sem modal e revogar.
