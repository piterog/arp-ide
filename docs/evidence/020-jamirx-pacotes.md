# Inventário local para a ADR 038

Em 2026-12-24, `cat /etc/fedora-release` retornou Fedora 45. Consultas locais sem instalação, atualização explícita de metadados, execução gráfica ou ativação de serviços.

## Instalação

`rpm -qa --qf "%{NAME} %{VERSION}-%{RELEASE} %{LICENSE}\n"` com filtro pelos candidatos, `rpm -q rust-std-static`, `rustc -V` e `cargo -V` identificaram:

- bubblewrap 0.13.1-1.fc45, LGPL-2.1-or-later.
- freerdp-libs 3.33.1-1.fc45, licença F abaixo.
- iproute 7.0.0-2.fc45, GPL-2.0-or-later AND NIST-PD.
- webkit2gtk4.1 e webkit2gtk4.1-devel 2.54.3-2.fc45, expressão composta consultável com `rpm -q --qf '%{LICENSE}\n' webkit2gtk4.1`.
- Rust, Cargo e rust-std-static 1.100.0-1.fc45. A versão ativa difere da candidata 1.92. `rustup toolchain list` falhou por ausência do comando.
- dnf5 5.4.8.0-2.fc45.

`rpm -q weston weston-libs-backend-rdp freerdp freerdp-devel freerdp-server` confirmou ausência dos cinco pacotes. `command -v dnf bwrap weston xfreerdp xfreerdp3 wlfreerdp rustc cargo ip` encontrou dnf, bwrap, rustc, cargo e ip em /usr/bin.

## Cache DNF

`dnf -C repoquery --available --queryformat "%{name} %{version}-%{release} %{license} %{repoid}\n" weston weston-libs-backend-rdp weston-libs freerdp freerdp-libs freerdp-devel freerdp-server bubblewrap` reúne os campos consultados em chamadas separadas com -C ou --cacheonly.

| Pacotes | fedora | updates | Licença declarada |
| --- | --- | --- | --- |
| weston, weston-libs, weston-libs-backend-rdp | 15.0.1-3.fc45 | sem resultado | MIT and CC-BY-SA-3.0 |
| freerdp, freerdp-libs, freerdp-devel, freerdp-server | 3.32.1-1.fc45 | 3.33.1-1.fc45 | F |
| bubblewrap | 0.12.0-1.fc45 | 0.13.1-1.fc45 | LGPL-2.1-or-later |

F corresponde a `Apache-2.0 AND HPND AND LGPL-2.1-or-later AND LicenseRef-Fedora-Public-Domain AND OFL-1.1`.

`dnf -C repoquery --available --requires weston-libs-backend-rdp` identificou weston-libs(x86-64) = 15.0.1-3.fc45 e bibliotecas libfreerdp-server3, libfreerdp3 e libwinpr3 com ABI 3. A consulta por arquivo com `dnf -C repoquery --available --whatprovides "*/rdp-backend.so"` falhou com “Cache-only enabled but no cache for repository "fedora"”. O caminho do módulo permanece incerto. O DNF informou inicialmente uma verificação de expiração de 01/12 e depois horários inconsistentes, incluindo o ano 2982427. A atualidade do cache permanece incerta.

## Procedência e limites

`dnf -C repoquery --available --queryformat "%{name} %{sourcerpm} %{url}\n" "weston*" "freerdp*" bubblewrap` indicou RPMs fonte de mesmo nome-base e versão das famílias acima. Referências primárias para revisão das receitas Fedora e respectivos projetos. [Weston](https://src.fedoraproject.org/rpms/weston) · [FreeRDP](https://src.fedoraproject.org/rpms/freerdp) · [Bubblewrap](https://src.fedoraproject.org/rpms/bubblewrap)

## Sondagem mínima de namespaces

Em seguida, foram executados `unshare --user --map-root-user -- /usr/bin/true` e `unshare --user --map-root-user --net -- /usr/bin/true`, cada um com prazo de 5 s. Ambos retornaram código 0, sem erro na saída padrão de erro. As sondas apenas mostram que essas duas criações mínimas foram aceitas nesta execução: não exercitam Bubblewrap, montagem, proteção contra a mesma conta, interface gráfica ou comunicação e não comprovam isolamento seguro para o JamirX.

Consulta posterior somente de leitura encontrou `newuidmap` e `newgidmap` no PATH e uma entrada para a conta corrente tanto em `/etc/subuid` quanto em `/etc/subgid`; os valores e o nome da conta não foram registrados. Isso não testa mapeamento subordinado, não prova isolamento de processos da mesma conta e não autoriza alteração de contas ou credenciais.

Uma sondagem posterior iniciou `unshare --user --map-root-user --map-auto` com um processo Python de curta duração, que verificou sem imprimir faixas ou IDs se `/proc/self/uid_map` e `/proc/self/gid_map` continham entradas com mais de um ID. Retornou código 0 e `uid_range_multiple=True`, `gid_range_multiple=True`. A sondagem não mudou contas nem credenciais persistentes; não trocou a identidade efetiva de processos, não testou o bootstrap nem demonstrou proteção de memória, sinais, descritores ou dados contra outros processos da mesma conta.

Outra sondagem mínima usou `unshare --user --map-root-user --map-auto --setgid 1 --setuid 1` e executou `id`; retornou código 0 com UID/GID internos 1. Um processo Python separado verificou o mapeamento do UID interno sem imprimir o valor no host e retornou `uid_subordinado_distinto=True`: nessa execução, ele mapeava para UID do host diferente da conta que iniciou a sonda. É apenas evidência da possibilidade dessa troca efêmera de identidade; não comprova isolamento contra a mesma conta, nem protege o bootstrap, memória, sinais, descritores, arquivos ou evidências. Nenhuma conta, arquivo de configuração ou credencial persistente foi alterado.

Duas sondas adicionais usaram arquivos exclusivamente sintéticos criados em diretórios temporários e o mesmo comando `unshare` com UID/GID internos 1. Na segunda, o processo filho confirmou leitura de um arquivo sintético permitido como controle positivo e recebeu `PermissionError` ao ler uma sentinela de outro diretório sintético com modo `0700`; o observador confirmou conteúdo inalterado. O processo retornou código 0 e informou `ALVO_PERMITIDO=True`, `SENTINELA_NEGADA`, `Sentinela preservada: True`. Os diretórios temporários das sondas foram removidos ao finalizar. Isso cobre apenas leitura por esse processo subordinado e permissões nesse arranjo; não testa escrita, sinais, memória, descritores, sockets, Weston ou um processo externo da mesma conta contra o bootstrap e não comprova a barreira do JamirX.

## Simulação de instalação, sem alterações

`dnf --cacheonly install --assumeno weston weston-libs-backend-rdp freerdp-devel` apresentou uma transação de 14 pacotes, download estimado de 19 MiB e 56 MiB adicionais em disco, com o cache então disponível. O DNF avisou que uma transação offline pendente, iniciada por `dnf5daemon-server`, seria invalidada por uma instalação. A operação foi abortada pela opção `--assumeno` com código 1; nenhum pacote foi instalado por esse comando. A lista e os custos dependem dos metadados locais e podem mudar. `dnf offline status` retornou código 1 por falta de privilégios; a transação pendente não foi inspecionada e seu conteúdo e estado atual não foram confirmados. Não executar a instalação no host até avaliar e preservar essa transação.

## Download para inspeção, sem instalação

A tentativa `dnf --cacheonly download` retornou código 1 porque o modo somente cache não permitiu baixar o pacote. Depois, `dnf download --arch=x86_64 --destdir /tmp/arp-jamirx-rpm-ElP8Ep weston weston-libs-backend-rdp` atualizou metadados e baixou somente os dois RPMs para esse diretório temporário; retornou código 0. Não foi executada instalação ou extração, nem iniciada sessão gráfica. Os pacotes baixados são `weston` e `weston-libs-backend-rdp` **15.0.2-1.fc45**, portanto o inventário inicial em cache de 15.0.1 está desatualizado. `rpm -Kv` retornou código 0 para ambos, com assinatura de cabeçalho reconhecida e digests de cabeçalho e payload OK pelo banco de chaves local. `rpm -qpl` no RPM do backend mostrou `/usr/lib64/libweston-15/rdp-backend.so`; `rpm -qp` informou licença `MIT and CC-BY-SA-3.0` para ambos. Isso não verifica a execução, a cadeia completa de dependências, a licença de componentes adicionais ou a compatibilidade.

O comando de download atualizou metadados de repositórios habilitados e não executou transação de instalação. Não foi possível consultar, sem privilégios, se a transação offline observada na simulação permanece pendente. Os RPMs permanecem em `/tmp/arp-jamirx-rpm-ElP8Ep` para eventual inspeção; não foram instalados nem publicados.

Para verificar opções documentadas sem instalar ou executar o programa, `rpm2cpio` e `cpio --to-stdout` extraíram em fluxo o manual `weston-rdp.7.gz` do RPM Weston 15.0.2; `gzip -dc` e busca textual examinaram seu conteúdo. O manual descreve suporte a múltiplos clientes/seats e opções TLS, mas a busca não encontrou `NLA` ou `NTLM`. A ausência no manual não prova ausência na implementação; tampouco prova autenticação de cliente ou exclusividade. Essas propriedades continuam bloqueadas até serem verificadas na versão e configuração efetivas.

A mesma inspeção em fluxo do manual `weston.ini.5.gz`, buscando `nla`, `ntlm`, seção `[rdp]` e opções de chave/certificado, não encontrou correspondências (`rg` retornou código 1). Trata-se de ausência nessas buscas textuais, não de prova de que a funcionalidade seja indisponível.

Para avaliar uma alternativa que não instale pacotes no host, `dnf download --arch=x86_64 --destdir /tmp/arp-jamirx-rpm-ElP8Ep weston-libs` baixou também `weston-libs-15.0.2-1.fc45.x86_64.rpm`; `rpm -Kv` verificou sua assinatura e digests com código 0. Os três RPMs foram extraídos com `rpm2cpio` e `cpio` somente para `/tmp/arp-jamirx-inspect-Z4bgZk`, selecionando entradas `./usr/*`; nenhum scriptlet de pacote foi executado. A primeira chamada ao executável extraído com apenas `usr/lib64` em `LD_LIBRARY_PATH` falhou com código 127 por não localizar `libexec_weston.so.0`. Ao acrescentar `usr/lib64/weston` ao caminho de bibliotecas, `weston --version` retornou código 0 e `weston 15.0.2`. Não foi iniciada sessão gráfica.

`readelf -d` mostrou que o módulo RDP extraído declara, entre outras, as bibliotecas Weston, FreeRDP e WinPR; `ldd` com os dois diretórios temporários mostrou resolução dessas bibliotecas e nenhuma linha `not found` na consulta filtrada. Essa consulta usou bibliotecas presentes no host e **não** carregou o módulo em uma sessão Weston nem demonstrou a configuração RDP, separação de processos ou isolamento. Os diretórios temporários permanecem para revisão; não houve instalação dos RPMs no sistema.

Posteriormente, a consulta local `dnf --cacheonly repoquery --available ... weston-devel` listou versões 15.0.1 e 15.0.2; `dnf download --arch=x86_64 --destdir /tmp/arp-jamirx-rpm-ElP8Ep weston-devel` baixou o RPM 15.0.2-1.fc45 x86_64, sem instalá-lo. `rpm -Kv` retornou código 0 com assinatura e digests verificados pelo banco de chaves local; `rpm -qpl` listou cabeçalhos libweston e arquivos pkg-config. Não foi compilado ou carregado módulo de compositor, e a lista de cabeçalhos não demonstra a viabilidade da proteção de foco.

O inventário comprova entradas locais de metadados. Permanecem pendentes disponibilidade atual dos RPMs, assinaturas, integridade, manutenção, revisão das licenças por componente, resolução de dependências e compatibilidade em execução. Nenhuma prova das barreiras de isolamento, captura ou entrada do JamirX foi realizada. A preparação depende da revisão técnica prevista na [ADR 038](../decisions/038-jamirx-arquitetura.md).
