# Jamirx · Cabeçalhos Weston 15.0.2

O GCC aceitou o cabeçalho público de libweston com os caminhos das dependências do host. A verificação foi limitada à sintaxe. A ligação e a execução permanecem pendentes.

## Integridade e extração

O RPM local passou em `rpm -Kv`. A assinatura OpenPGP V4 RSA/SHA256 do cabeçalho (impressão digital `4f50a6114cd5c6976a7f1179655a4b02f577861e`) e os resumos SHA256 do cabeçalho e do conteúdo retornaram `OK`. A consulta `rpm -qp --scripts` teve saída vazia.

```bash
rpmfile=/tmp/arp-jamirx-rpm-ElP8Ep/weston-devel-15.0.2-1.fc45.x86_64.rpm
rpm -Kv "$rpmfile"
rpm -qp --scripts "$rpmfile"
rpm -qpR "$rpmfile"
rpm -qpl "$rpmfile"
tmp=$(mktemp -d /tmp/arp-jamirx-headers-XXXXXX)
cd "$tmp"
set -o pipefail
rpm2cpio "$rpmfile" | cpio -id --no-absolute-filenames './usr/include/*.h' './usr/lib64/pkgconfig/*.pc' './usr/share/pkgconfig/*.pc'
find usr -name '*.h' | wc -l
```

O diretório temporário /tmp/arp-jamirx-headers-qidOFP contém 27 cabeçalhos e três arquivos de metadados. O cpio processou 477 blocos. A extração dispensou instalação e execução de scriptlets. O diretório permanece disponível para revisão.

## Ferramentas e dependências

`which pkg-config cc rpm2cpio cpio` encontrou os quatro executáveis em `/usr/bin`. As consultas `pkg-config --version` e `cc --version` retornaram 2.5.1 e GCC 16.2.1 (Red Hat 16.2.1-3).

| Módulo | Mínimo do RPM | Host via `pkg-config --modversion` |
| --- | --- | --- |
| pixman-1 | 0.25.2 | 0.46.2 |
| wayland-server | 1.22.0 | 1.26.0 |
| xkbcommon | 0.5.0 | 1.13.1 |

`rpm -q weston weston-libs weston-devel` indicou ausência dos três pacotes. O RPM exige weston e weston-libs 15.0.2-1.fc45 e libweston-15.so.0 de 64 bits. O pkg-config do host falhou ao consultar libweston-15 e weston. Com o caminho temporário, os três módulos abaixo retornaram 15.0.2.

```bash
export PKG_CONFIG_PATH="$tmp/usr/lib64/pkgconfig:$tmp/usr/share/pkgconfig"
pkg-config --modversion libweston-15 weston libweston-15-protocols
pkg-config --cflags --define-variable=prefix="$tmp/usr" libweston-15
```

O último comando também redirecionou o caminho de pixman para o diretório temporário. O teste com essas opções falhou (código 1) em `libweston.h:38` por falta de `pixman.h`.

```bash
printf '#include <libweston/libweston.h>\n' | cc -fsyntax-only -x c $(pkg-config --cflags --define-variable=prefix="$tmp/usr" libweston-15) -
printf '#include <libweston/libweston.h>\n' | cc -fsyntax-only -x c -I"$tmp/usr/include/libweston-15" $(pkg-config --cflags pixman-1 wayland-server xkbcommon) -
```

O segundo teste retornou 0 com aviso de atributo `deprecated` ignorado em `libweston.h:2508`. Para repetir a verificação, usar o caminho explícito de libweston e os flags do host. A biblioteca e os protocolos XML ficaram fora da extração. Posteriormente, o arquivo C sintético foi compilado e ligado como biblioteca temporária, incluindo `weston/weston.h`; o símbolo foi listado, sem carga no compositor, conforme [evidência 022](022-jamirx-foco-weston.md). A prova de foco e a entrega de eventos continuam sem avaliação.

## Inventário estático adicional · 2026-12-26

`nm -D --defined-only` na biblioteca `libweston-15.so.0.0.2` extraída do RPM listou, entre outros, símbolos para inicializar um seat, notificar teclas/botões e iniciar ou terminar grabs. Busca `rg` nos cabeçalhos de desenvolvimento extraídos encontrou declarações de `weston_pointer_start_grab`, `weston_keyboard_start_grab` e sinais de foco e de criação de seat. A mesma busca textual não encontrou declarações dos símbolos pesquisados `weston_seat_init`, `notify_button` ou `notify_key` nos cabeçalhos extraídos. Um símbolo dinâmico presente não estabelece API pública, assinatura suportada ou estabilidade; essas buscas também não provam ausência de outra interface adequada.

Nenhuma função inventariada foi chamada e nenhum compositor foi iniciado. Não há demonstração de uma forma pública de criar entrada sintética, vincular superfície/cliente ou controlar a entrega atomicamente. Essas decisões continuam pendentes para a configuração do experimento.
