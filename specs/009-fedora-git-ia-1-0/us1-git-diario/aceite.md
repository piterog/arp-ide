# Aceite · US1 Git diário e remoto

**Data:** 30/12/2026. **Estado:** US1 aceita pelo proprietário no escopo e com os
limites apresentados neste documento. T049–T064 e T006–T009 concluídas.
O aceite não representa publicação de versão ou conclusão da 1.0.

## Escopo apresentado

Git diário por arquivo no Fedora: status, comparação staged/unstaged, stage/unstage
observados, revisão e commit, Fetch/Pull/Push pelo upstream, diagnóstico, feedback e
cancelamento. Base: [US1 da spec](../spec.md), [contrato](contracts/interface.md) e ADRs
[022](../../../docs/decisions/022-git-remoto-do-projeto.md),
[045](../../../docs/decisions/045-fetch-git-sistema.md) e
[046](../../../docs/decisions/046-revalidacao-visao-git.md).

| Critério US1 | Evidência apresentada | Limite da conclusão |
| --- | --- | --- |
| Comparar staged/unstaged com lados identificados e voltar | Serviço, componentes e desktop de comparação; índice, HEAD e disco preservados; T051/T063. | Comparação textual nos formatos suportados; o executor desktop com namespaces externos foi recusado. O modo Fedora/D-Bus passou com Landlock/seccomp mantidos. |
| Stage/unstage e commit por arquivo | Revisão opaca da ADR 046, recusa de alteração externa e atualização obrigatória; revisão de commit e identidade; serviço/desktop T054/T063 e commits reais de demonstração T060. | Token protege stage/unstage nesta primeira fatia; não é snapshot transacional de commit/remotos nem garantia contra corrida posterior à última conferência. |
| Sincronizar upstream e apresentar progresso/resultado | Fetch/Pull/Push locais, 28 cenários sintéticos SSH/HTTPS de T057/T058 e caminho positivo SSH real no GitHub pela interface na T060. | SSH real somente na conta/alvo/configuração testados; HTTPS real e todos os helpers não foram validados. Sem tags/prune nesta fatia de Fetch. |
| Informar ausência de upstream, falhas, conflitos e rejeição | Serviço Git e casos de transporte, testes de componentes e desktop; sem force e sem rollback presumido. | Casos negativos remotos foram provocados nas fixtures, sem alterar credenciais do serviço real. |
| Recusar estado/autorização obsoletos | Geração de confiança antes/depois da fila e na entrega, janela/workspace, revisão observada, cancelamento/revogação e atualização; T054–T056. | Garantias por operação e ADR; não prometer recusa atômica de toda mudança externa em qualquer operação. CANCELLED não distingue todas as origens. |
| Usabilidade e ciclo de vida | Loading, bloqueio compartilhado, check temporário, teclado, serialização, cancelamento/coleta e prazo integral; T055/T056/T060/T063. | Leitor de tela não validado; coleta final limitada aos processos observados; cancelamento não desfaz efeitos anteriores. |

## Revisão candidata e verificações

Release 0.1.0, SHA-256:
`65df1677ea1cb69e95ea56b7c251123172547087f4ef04fd5adb292f0e2af6ac`.
O build da T063 reproduziu o executável da T060. A árvore fonte permanece local com
alterações não commitadas; o HEAD isolado não identifica todo o candidato. Hashes e
resultados em [verification.json](../../../docs/evidence/assets/us1-final/verification.json).

- Frontend: 163 passaram e um todo de clipboard/IME/atalhos nativos do editor.
- Rust selecionado: Git 66 passaram/quatro especiais ignorados; IPC integração seis,
  filtro IPC quatro, operações quatro e segurança seis passaram. Um caso do filtro
  IPC verifica preferência de IA já existente; não constitui entrega de IA.
- Tipos, lint, Prettier, Clippy, formato Rust e build offline passaram.
- Quatro specs desktop locais passaram nos ambientes registrados. Tentativas falhas,
  correção do seletor da fixture e recusa com namespaces foram preservadas na evidência.
- T060: dois commits sintéticos, dois Push, dois Fetch e dois Pull executados pela
  interface no alvo autorizado `piterog/test_arpi`; ambos os clones terminaram limpos.

Os especiais de transporte e prazo ignorados na suíte geral têm execuções explícitas
T055/T057/T058. Não foram repetidos na T063 nem houve novo envio ao GitHub. A medição
especial de histórico não foi executada nessa rodada. Não se afirma aprovação da
suíte Rust inteira, auditorias de dependências ou empacotamento.

## Riscos e pendências que acompanham o escopo

1. Fetch confia na configuração Git/SSH do projeto e da conta, inclusive includes,
   que pode executar comandos e redirecionar destino (ADR 045). Não há snapshot ou
   endpoint garantido. Pull/Push mantêm sua política distinta da ADR 022.
2. Revalidação, cancelamento e revogação não garantem rollback ou atomicidade contra
   processos externos; erro após início pode significar alteração já realizada.
3. A comparação deve ser usada no ambiente Fedora validado. A recusa do executor com
   namespaces externos continua registrada, sem desativar as proteções internas.
4. Teclado foi exercitado; acessibilidade completa e leitor de tela não foram validados.
   Avisos de portal/GVfs/AT-SPI e Vite/jsdom permaneceram explícitos.
5. Memória foi amostrada durante quatro cenários: não é pico garantido, idle/startup,
   projeto PHP médio, teste prolongado de vazamento ou comparação com PhpStorm. Metas
   gerais de PERFORMANCE não foram declaradas atingidas.
6. Seleção por trecho/linha, descarte/stash, expansão de histórico/branches/conflitos,
   configuração e recursos de IA (US2–US6) continuam em suas tarefas. A matriz geral
   de formatos/operações avançadas e a relação entre versões/RPM não se encerram com US1.

Não há falha funcional demonstrada ainda pendente no recorte revisado na T061;
essa conclusão não equivale a ausência geral de bugs. A aprovação solicitada é apenas
desta entrega US1 no Fedora com esses limites, não da 1.0, de outras plataformas ou
de uma publicação. Os dois commits sintéticos ficam no repositório de testes sob
controle do proprietário; nenhuma exclusão remota automática.

## Decisão e encerramento

A T064 exigia apresentar evidências, pendências e riscos antes do encerramento.
Após receber o resumo e a pergunta “Você aprova o encerramento da US1 nesse escopo e
com esses limites?”, o proprietário respondeu **“Sim”**, em 30/12/2026.

**Decisão:** aceite explícito da US1 no Fedora com o escopo, resultados e limites
acima, sem ressalva adicional. Registrada a conclusão de T064 e T006–T008 e atualizado
o estado no roadmap, changelog e evidência 012. O aceite não elimina as limitações,
não encerra outras histórias e não autoriza publicação ou repetição de envios remotos.

Referências: [evidência cronológica 012](../../../docs/evidence/012-fedora-1-0.md),
[inventário e revisão 027](../../../docs/evidence/027-us1-git-inventario.md),
[roadmap](../../../docs/ROADMAP.md) e [tarefas](../tasks.md).
