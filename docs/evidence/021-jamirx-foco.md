# JamirX · pesquisa de identidade e foco na sessão gráfica

**Estado:** pesquisa documental, 24/12/2026; nenhum compositor, mecanismo de foco ou cliente JamirX foi executado ou validado.

O [livro do protocolo Wayland](https://wayland.pages.freedesktop.org/wayland.freedesktop.org/docs/book/Protocol.html) descreve foco de teclado e ponteiro administrado pelo compositor, coordenadas locais às superfícies e regras de eventos. A documentação consultada não demonstra uma operação disponível a um cliente externo comum que autentique a identidade de outra aplicação e combine verificação de foco e entrega de entrada de forma atômica. Verificar foco antes de um evento, por si só, não prova que ele não mude antes da entrega.

A documentação da [Libweston](https://wayland.pages.freedesktop.org/weston/toc/libweston.html) apresenta APIs para construção de compositores; suas [interfaces de compositor](https://wayland.pages.freedesktop.org/weston/toc/libweston/compositor.html) não são, por essa descrição isolada, prova de uma interface externa autenticada com a atomicidade exigida pela ADR 039. A documentação consultada é de versão upstream diferente da candidata Fedora Weston 15.0.2; não estabelece as capacidades efetivas desse pacote.

Consulta posterior ao [cabeçalho upstream de libweston 15.0.2](https://github.com/wayland-mirror/weston/blob/15.0.2/include/libweston/libweston.h) encontrou estruturas internas de ponteiro com referência e sinalização de foco e interfaces de grab. A [entrada do Weston](https://chromium.googlesource.com/external/anongit.freedesktop.org/git/wayland/weston/+/refs/tags/upstream/15.0.2/frontend/main.c) inclui carregamento de módulos. Essas interfaces tornam plausível investigar um componente dentro do compositor; não demonstram interceptação universal ou uma operação atômica e autenticada que associe processo, superfície, fixture e entrega de evento. A correspondência do código upstream com o RPM baixado e a viabilidade de um componente no compositor não foram verificadas.

Um mecanismo no domínio do compositor é uma direção a investigar, não uma solução escolhida. Exigiria projeto, aprovação, autenticação da identidade do alvo, proteção do canal, tratamento da troca de foco e provas sintéticas na configuração real. Uma VM ou sessão dedicada também não prova, por si, que o evento atinge a janela correta. A ausência de evidência neste levantamento não prova que o requisito seja impossível.

A [ADR 040](../decisions/040-jamirx-foco-weston.md) propõe um experimento restrito com módulo no compositor; sua preparação foi aprovada pelo proprietário, sem autorizar sessão gráfica ou demonstrar essas garantias.

**Portão:** sem um mecanismo definido, aprovado e demonstrado para identidade, foco e entrega, a integração que envia entrada e o piloto permanecem indisponíveis. Nenhum resultado desta pesquisa altera a constituição ou aprova mudança de arquitetura.
