# 005 · Confiança lembrada, busca interna, Git à direita e árvore com ícones

Fedora 45 Workstation (kernel 7.3.6-300.fc45), Rust 1.100.0, Node 24.22.3, WebKitGTK 2.54.3,
git-core 2.56.1. Sem `rg` no PATH do sistema (`type rg` no fish não encontra). Nada foi instalado.
Testes em repositórios de demonstração descartáveis em `/tmp/arp-poc-validation-*`.

![Git à direita em três colunas e árvore com ícones e ignorados esmaecidos](005-git-e-arvore.png)

Janela de 1600 × 900 com o repositório de demonstração, depois de um `.gitignore` com `vendor/` e
`node_modules/`. Os dois aparecem esmaecidos na árvore; cada arquivo tem o ícone do seu tipo.

## US1 · Confiança lembrada (ADR 023)

- Teste Rust `trust_is_remembered_per_folder_identity_and_path`: lembrar e reabrir, registro 0600
  sem o caminho, pasta renomeada ou recriada volta a perguntar, revogar duas vezes, registro 0644,
  campo extra ou versão 2 recusados, outra janela sem acesso.
- Desktop: `startup`, `session` e `git-file-comparison` reabrem a pasta confiada e confirmam que o
  modal não aparece e que o projeto já abre confiável (`expectRememberedTrust`). Pastas nunca
  confiadas continuam mostrando o modal.

## US2 · Busca interna (ADR 024)

Mesmo serviço, chamado pelo teste ignorado `measure_search_on_a_real_project` em release, sobre o
próprio repositório do ArP (com `node_modules` e `src-tauri/target` ignorados). O tempo vai do
início ao evento final e inclui a leitura dos eventos a cada 10 ms, como na interface. A versão
anterior foi medida do mesmo jeito a partir do commit `ea65067`, com o `rg` 13.0.0 que acompanha
o VS Code apenas para essa comparação.

| Consulta | Resultados | Antes, processo `rg` | 005, embutida |
| --- | --- | --- | --- |
| literal `function` | 612 | 254 ms e 242 ms | 101 ms e 112 ms |
| regex `fn \w+\(` | 918 ocorrências em 917 linhas | 353 ms e 355 ms | 162 ms e 162 ms |

As contagens batem com `rg --count-matches` no mesmo diretório. A busca não ficou mais lenta.

- `cargo test --test search`: literal, regex, regex inválida com diagnóstico, `.gitignore`,
  `.ignore`, `.git/info/exclude`, ocultos, binário, não UTF-8, links, limite, cancelamento e prazo.
- A suíte desktop `poc` busca o marcador do repositório de demonstração pela interface.

## US3 · Git à direita

- Barra só de ícones com nome acessível e dica; três colunas a partir de 880 px e abas abaixo
  disso. O formulário de commit fica fixo na coluna de alterações e, nas abas, também aparece sob a
  aba central, para revisar e confirmar sem trocar de aba.
- Desktop: `git-file-comparison`, `git-history`, `git-sync`, `git-status-bar`, `workbench` e `poc`
  passam no layout novo. A janela de teste tem 900 × 600, então o painel usa as abas.
- Vitest cobre a lista de branches, a preseleção na comparação, a sincronização delegada ao rodapé
  e o pedido de branches do rodapé feito durante uma leitura de status.

## US4 · Árvore (ADR 025)

- Teste Rust `marks_entries_from_project_ignore_files_without_trust`: o explorador marca o que os
  arquivos de ignore do projeto excluem, sem confiança e sem executar Git.
- 36 SVGs do Material Icon Theme 5.41.0 (MIT), revisados: só `svg`, `g` e `path`. Licença em
  `src/assets/file-icons/LICENSE`. Vitest cobre nome, extensão mais longa, `.env.*` e padrão.

## Bateria completa · 18/12/2026

Release `6b5a34f9248e2ab33a8a2a533559e2087ffdf6975f3522759da220aadc60e562`.

- Passaram: typecheck, ESLint, Prettier, Vitest (122 testes e 1 pendente), `cargo fmt`, `cargo clippy
  -D warnings`, `cargo test`, integração Python, MiniBrowser (teclado e menus, layout).
- Desktop que passaram: startup nas cinco variantes, language-channel, language-isolation,
  two-workspaces, poc, workbench, language-crash, language-server-request, terminal com Fish e com
  Bash, altura do terminal, sessão v1, launch, windows, git-sync, git-history, git-file-comparison e
  git-status-bar.
- Falhou: `security` no D-Bus privado, 2 de 3. Falha só o probe do cofre, como antes da 005 (ver
  Limitações).

## Limitações

- A largura do Git não entra na sessão salva; volta ao padrão ao reabrir.
- A suíte `security` no D-Bus privado falha no probe do cofre porque esse barramento não tem
  Secret Service, como nas baterias anteriores. Rodar no cofre real precisa de nova autorização.
- A constituição do projeto ainda cita o ripgrep; mudá-la cabe ao proprietário.
