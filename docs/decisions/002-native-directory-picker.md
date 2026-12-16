# ADR 002 — Seletor nativo de diretório para abrir workspace

**Status**: Aprovada pelo proprietário na conversa de 2026-12-01.
**Data**: 2026-12-01

## Contexto

A T011 precisa abrir um workspace após seleção explícita em diálogo nativo. O comando Rust deve
receber o caminho diretamente do seletor, validar a raiz pelo descritor seguro T006 e manter o
caminho fora da interface. Tauri 2 não inclui o seletor de diretório no núcleo.

## Alternativas

- Usar o plugin oficial `tauri-plugin-dialog` apenas pela API Rust.
- Invocar o seletor do portal/GTK diretamente, adicionando integração nativa própria.
- Permitir que o frontend escolha e envie um caminho ao comando IPC, o que não permite ao Rust
  comprovar que a raiz veio de uma escolha nativa.

## Decisão

Adicionar `tauri-plugin-dialog = 2.8.4` ao Cargo com `default-features = false` e
`xdg-portal`, e registrá-lo no runtime. A feature GTK padrão conflita com o `gtk-sys` já usado
pela versão GTK do Tauri nesta PoC. O portal XDG evita duplicar a ligação nativa. Esta feature
requer `zenity` e um backend XDG Desktop Portal; ambos serão verificados no Fedora e descritos
no guia do ambiente. O comando
`workspace_open` chama o seletor nativo de diretórios pela API Rust, obtém o resultado no backend
e só então abre a raiz com `WorkspaceRegistry`. Adicionar `@tauri-apps/api = 2.13.0` para chamar
os comandos Rust tipados. Não instalar os bindings JavaScript do Dialog, não conceder permissões
`dialog:*` à WebView e não habilitar acesso de filesystem/assets por plugin. Cancelar o diálogo
retorna `CANCELLED` sem alterar estado.

O plugin oficial documenta suporte a Linux, API Rust e seleção de diretórios. Sua API JavaScript
também inclui caminhos escolhidos em escopos de filesystem/assets; por isso esta proposta usa
somente Rust, mantém a capability da WebView restrita e deixa a validação de caminho no backend.
Fontes: [documentação Tauri do plugin Dialog](https://v2.tauri.app/plugin/dialog/),
[repositório oficial de plugins](https://github.com/tauri-apps/plugins-workspace/tree/v2/plugins/dialog).

## Consequências

- Cargo.lock ganhará a crate e dependências transitivas do plugin; nenhuma dependência JavaScript
  será necessária para a integração do seletor. A API central Tauri será uma dependência frontend
  direta para o IPC tipado.
- O plugin usa licença Apache-2.0 OR MIT e MSRV 1.90; o projeto preserva `rust-version = 1.92`.
- A opção de portal adiciona `zenity` como requisito de runtime do Fedora.
- As versões e hashes resolvidos ficam registrados nos lockfiles e no inventário.
- O teste desktop deve verificar abrir, cancelar e reabrir workspace, além do isolamento entre
  duas janelas. Nenhum caminho profissional será usado nos testes.

## Aprovação

Proprietário respondeu “sim” à proposta em 2026-12-01. A aprovação cobre o plugin Dialog pela
API Rust e a API central `@tauri-apps/api` necessária para chamar os comandos próprios; não cobre
permissões de filesystem/assets nem os bindings JavaScript do Dialog.
