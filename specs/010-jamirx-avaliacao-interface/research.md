# Pesquisa · JamirX

**Estado:** decisões de planejamento e hipóteses; não são demonstração de funcionamento ou aprovação técnica. Pesquisa local somente de leitura em 24/12/2026; documentação externa consultada na mesma data.

## R1 · Governança

- **Decisão:** usar a exceção restrita da constituição 3.0.0, aprovada na [ADR 037](../../docs/decisions/037-proposta-constituicao-jamirx.md). Não habilitar execução dependente até obter ADR técnica aprovada e demonstrar isolamento, identificação do alvo, cancelamento, falhas e proteção de evidências.
- **Motivo:** a aprovação de direção e da emenda não demonstra proteção do ambiente. A IA integrada ao ArP mantém suas restrições; commit/push automáticos, comandos arbitrários e dados reais estão fora da exceção.
- **Alternativas:** manter apenas avaliação sem mutações; rejeitada como direção de produto pelo proprietário para os cenários de fixture. Executar no desktop cotidiano sem contenção não atende aos limites aprovados.

## R2 · Ambiente e interação

- **Decisão:** investigar como primeira candidata uma sessão gráfica dedicada e descartável, com uma única instância do ArP e fixture, observação visual e entrada de ponteiro/teclado. Definir o mecanismo somente após prova e ADR; não enviar entrada ao desktop cotidiano por padrão.
- **Motivo:** reduzir ambiguidade de janela e exposição de dados. Sessão separada não é, por si só, prova de isolamento de arquivos, rede, credenciais ou processos.
- **Observado:** Fedora 45, GNOME/Wayland; encontrados `WebKitWebDriver`, `xdotool`, `gdbus`, `busctl` e `bwrap`. `Xvfb`, `ydotool`, `wtype`, `weston` e `grim` não foram encontrados no PATH. A consulta `tauri-driver --version` falhou por opção não aceita; versão não confirmada. Não houve teste de captura ou injeção.
- **Candidatos:** o [portal RemoteDesktop XDG](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.RemoteDesktop.html) documenta sessão e entrada com consentimento; captura precisa ser avaliada junto a ScreenCast. O [GNOME Remote Desktop](https://github.com/GNOME/gnome-remote-desktop/blob/main/README.md) documenta modos de sessão, mas sua configuração, conectividade e controle neste ambiente não foram testados. Não ativar serviços ou rede como pressuposto.
- **Alternativas:** WebDriver/Tauri Driver é usado na suíte existente, mas a suíte consulta DOM e executa código na WebView, o que não demonstra teste visual por mouse e teclado. `xdotool` existir sob XWayland não demonstra controle de janelas nativas Wayland. Ver [evidência desktop](../../docs/poc/evidence/desktop.md). Escolha final depende de prova controlada, compatibilidade Fedora e aceite técnico.

## R3 · Limites e isolamento

- **Decisão:** projetar uma barreira independente de observações da IA: ambiente de execução segregado com acesso somente à aplicação, fixture e recursos estritamente necessários; credenciais e dados reais indisponíveis. A identificação da janela e fixture e a integridade das barreiras precisam ser comprovadas, inclusive em falhas.
- **Motivo:** pedir ao agente que não clique fora do alvo, usar coordenadas ou confiar em um marcador não impede atingir outro aplicativo ou arquivo. Sessão gráfica exclusiva também não resolve acesso ao sistema de arquivos por si só.
- **Alternativas:** namespace/sandbox do SO com sessão gráfica própria ou máquina isolada descartável, conforme provas e viabilidade. O script existente isola rede e processos para testes, mas não comprova isolamento completo de arquivos nem da sessão; não reutilizar como prova. A escolha e suas limitações exigem ADR técnica aprovada.
- **Política:** uma única execução ativa no piloto, um único alvo e fixture; limitar tempo, quantidade de ações, armazenamento e capturas em ADR técnica com valores fundamentados em medições. Cancelar interrompe ações futuras e relata estado incerto, sem presumir reversão.

## R4 · Avaliação e relatórios

- **Decisão:** separar contrato do avaliador dos meios de interação; manter relatórios iniciais locais, identificados como externos, com cenários, observações, achados, fontes e lacunas. Produzir um relato parcial mesmo em interrupção quando possível; se gravação falhar, mostrar erro e não anunciar relatório salvo.
- **Motivo:** manter rastreabilidade e evitar inventar evidência ou confundir sugestão e bug. A escolha de linguagem e implementação fica para ADR/etapa posterior, sem adicionar dependência ou serviço por esta pesquisa.
- **Alternativas:** relatórios de execução puramente automatizados não atendem sozinhos à avaliação crítica; resultados de um modelo sem referências observáveis não são prova. Candidato de modelo/execução ainda não escolhido; nenhum provedor externo ou chamada real autorizado.
- **Privacidade:** material sintético, revisão de evidências antes de compartilhar e redação de dados sensíveis. Qualquer envio a provedor externo requer prévia e autorização explícita específica conforme constituição; caso indisponível, não enviar e registrar bloqueio.

## R5 · Piloto e seleção

- **Decisão:** verificar primeiro a interação visual e o isolamento com alvo e dados sintéticos; apresentar os fluxos efetivamente disponíveis ao proprietário para escolher um piloto existente. Após escolha, definir roteiro e critério antes da execução.
- **Alternativas:** decidir já um fluxo ou pressupor que o fetch bloqueado esteja disponível; rejeitadas porque o proprietário reservou a escolha e o fetch ainda não está liberado.
- **Estado:** nenhuma tecnologia, fluxo piloto, dependência, serviço, chamada real ou repositório externo foi aprovado por este planejamento. Incertezas técnicas são portões de prova, não resultados afirmados.
