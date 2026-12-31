# JamirX · protótipos para provas

Esta crate contém modelos **em memória e com dados fictícios** para preparar provas:
uma sequência restrita de ações e um registro de observações. Os sinais de janela,
foco, tempo e evidência são fornecidos pelo teste e não são autenticados. A política
não controla nem identifica o ArP, não aplica isolamento e não pode autorizar ações
reais. Uma conclusão do registro indica cobertura das etapas, não aceite do produto.
O registro identifica as etapas previstas e recusa duplicatas, IDs desconhecidos e
mais de 256 etapas nesta simulação; esse valor não define limite para o produto.

Para executar os testes locais sem baixar dependências:

```sh
cargo test --offline --manifest-path tools/jamirx/Cargo.toml
```

`tests/subuid_probe.py` é uma sonda separada de permissões com arquivos sintéticos
criados e removidos por ela. Requer Linux, `unshare`, mapeamentos subordinados e um
usuário comum. Verifique os pré-requisitos e execute-a pela raiz do repositório:

```sh
python3 -B tools/jamirx/tests/subuid_probe.py
```

O resultado cobre somente o arranjo local de arquivos e identidades da sonda. `EACCES`
não identifica qual política causou a recusa; o resultado não
comprova isolamento da sessão, do bootstrap, de processos da mesma conta ou do JamirX.
Os portões e provas abrangentes estão na [ADR 039](../../docs/decisions/039-jamirx-configuracao.md)
e no [roteiro de isolamento](../../docs/evidence/015-jamirx-isolamento.md).

O modelo C de foco da [ADR 040](../../docs/decisions/040-jamirx-foco-weston.md) pode
ser compilado e testado com dados fictícios, sem iniciar o Weston ou uma sessão gráfica:

```sh
python3 -B tools/jamirx/tests/weston_focus_probe.py
python3 -B -m unittest discover -s tools/jamirx/tests -p 'test_*.py'
```

A geração de foco vem do chamador e não é autenticada; o resultado não demonstra
atomicidade ou entrega de eventos reais. O ponto de entrada experimental do módulo
retorna erro sem registrar hooks. O roteiro usa processos temporários e verifica seus
grupos originais; ele não detecta descendentes que escapem do grupo ou da sessão.

`tests/same_uid_probe.py` cria dois processos sintéticos da mesma identidade para
verificar permissão e existência com `kill(pid, 0)`:

```sh
python3 -B tools/jamirx/tests/same_uid_probe.py
```

O sinal zero não é entregue ao alvo. Esse resultado não prova entrega de sinais,
isolamento de processos ou segurança do bootstrap real.

O módulo `protocol` simula em memória uma única ação: vínculo, prontidão do
observador, tentativa de despacho, observação e interrupção. Os sinais e
identidades são fictícios; não há transporte, autenticação ou garantia de
causalidade. A simulação não cobre a sequência entre ações, nem valida foco,
entrega de eventos ou isolamento reais.

`tests/bootstrap_functional_probe.py` é um harness funcional separado que
cria somente seu próprio filho sintético para verificar uma requisição fixa,
ambiente, argumentos, descritor sentinela e encerramento do grupo original.
Ele não representa o bootstrap real nem prova proteção contra processos da
mesma conta ou coleta de descendentes que escapem do grupo.

```sh
printf '{"version":1,"operation":"synthetic_probe"}' | python3 -B tools/jamirx/tests/bootstrap_functional_probe.py
```
