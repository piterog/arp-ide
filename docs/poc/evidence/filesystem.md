# Baseline de arquivos do editor — 2026-12-01

## Vetores T013

`fixtures/editor/` contém bytes fixos para UTF-8/Unicode com LF, BOM UTF-8 com CRLF, EOL misto,
duas revisões conflitantes, uma edição recuperável e um alvo sem bits de escrita. Os três testes
de `src-tauri/tests/filesystem.rs` passaram no Fedora 45 usando release, offline e lockfile:

- A abertura atual por `WorkspaceRegistry::open_file` lê as três amostras pelo workspace e
  preserva cada byte; isso valida apenas leitura autorizada, não classificação de encoding.
- As duas revisões de conflito e o buffer de recuperação são distintos. A fixture não afirma
  que o produto detecte ou resolva conflito.
- O modo da fixture somente leitura é `0444`.

## Baseline antes da correção

O estado atual expõe apenas um `File` para leitura segura do caminho relativo. Ainda não existem
`FileRevision`, digest SHA-256, identificação de BOM/EOL, limite de 16 MiB, escrita atômica,
verificação de permissão/revisão, códigos de conflito/encoding, nem persistência ou restauração
de buffer. As amostras de conflito e recuperação são, portanto, vetores de regressão. Nenhuma
escrita foi feita nas fixtures durante esta baseline; foram usadas cópias temporárias.

## Comando executado

`cargo test --manifest-path src-tauri/Cargo.toml --release --offline --locked --features tauri/custom-protocol --test filesystem`

Resultado: 3 testes passaram. Nenhum teste de salvamento ou recuperação foi declarado como
executado nesta etapa.

## T015 após a implementação

O serviço calcula SHA-256 sobre bytes brutos, aceita UTF-8 com/sem BOM, converte EOL uniforme
para o buffer e restaura o separador no salvamento. EOL misto é retornado como somente leitura;
UTF-8 inválido e dados com NUL retornam `UNSUPPORTED_ENCODING`. O salvamento confere a revisão,
recusa arquivos sem bits de escrita e substitui por temporário no diretório autorizado, mantendo
os bits Unix de permissão.

Passaram sete testes de filesystem, incluindo round-trip de BOM/CRLF, alteração externa detectada,
preservação dos bytes externos em conflito, arquivo `0444`, traversal e limite de 16 MiB. O digest
é uma verificação otimista: permanece a pequena janela entre a última leitura e o rename indicada
na ADR 003.

## T017 — recuperação local

`services/recovery.rs` grava JSON em `app_data_dir/editor-recovery`, com modo `0700` no diretório e
`0600` no snapshot. O nome deriva do dispositivo/inode da raiz autorizada e do caminho relativo;
o caminho absoluto não é persistido. O backend valida digest de conteúdo, revisão base, EOL,
encoding e limites. O write reabre o arquivo autorizado e recusa revisão divergente. A interface
usa debounce de 1 s, exige escolha de restaurar/descartar, não aplica conteúdo automaticamente e
bloqueia save se o digest base divergir do arquivo atual.

`cargo test` passou: 34 testes Rust (11 unitários, 9 filesystem, 5 IPC e 9 workspace). Os novos
testes verificam reabertura do workspace, modo privado, preservação e apresentação do conflito,
descarte condicionado ao digest e recusa de buffer acima de 16 MiB. No frontend, 14 testes passaram
e 1 cenário gráfico segue `todo`. `npm run typecheck` e `npm run build` passaram. A sessão desktop
real ainda não foi exercitada.
