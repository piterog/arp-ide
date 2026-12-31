# Contrato · workflow de diagnóstico

- Evento `workflow_dispatch`, sem entradas; acesso `contents: read`; timeout explícito.
- Runner macOS 15 ARM64; registrar commit, `sw_vers`, arquitetura, Node, Rust e Cargo sem expor segredos.
- Executar `npm ci`, build frontend e `cargo check --locked` para `aarch64-apple-darwin` sem `continue-on-error`.
- Não publicar artefato ou release, nem produzir um pacote de instalação. Não executar o aplicativo ou usar dados de projeto do colega.
- Logs são a saída; falha não implica regressão Fedora e sucesso não prova instalação, GUI, segurança ou paridade macOS.
