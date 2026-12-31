import { mount, flushPromises } from '@vue/test-utils'
import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import GitPanel from '../../src/modules/git/GitPanel.vue'
import type { GitRequest } from '../../src/shared/contracts/poc'
const mock = vi.hoisted(() => ({
  invoke: vi.fn(),
  create: vi.fn(),
  dispose: vi.fn(),
}))
vi.mock('../../src/modules/editor/monaco', () => ({
  createReadOnlyComparison: mock.create,
}))
vi.mock('@tauri-apps/api/core', () => ({
  invoke: mock.invoke,
  Channel: class {
    onmessage?: (event: unknown) => void
  },
}))
const id = '123e4567-e89b-42d3-a456-426614174000'
let panel: ReturnType<typeof mount> | undefined
beforeEach(() => {
  vi.clearAllMocks()
  mock.create.mockReturnValue({ dispose: mock.dispose })
})
it('compara por escopo, distingue ausência de vazio e descarta modelos ao fechar', async () => {
  mock.invoke.mockImplementation(async (command, args) => {
    if (command !== 'git_start') return
    const data =
      args.request.type === 'status'
        ? {
            type: 'status',
            revision: 'observed-fixture',
            entries: [
              {
                index: 'A',
                worktree: 'M',
                path: 'arquivo.php',
                originalPath: null,
              },
            ],
          }
        : {
            type: 'fileComparison',
            path: 'arquivo.php',
            scope: args.request.scope,
            left: { state: 'absent', text: null, revision: null },
            right: { state: 'present', text: '', revision: 'abc' },
          }
    args.onResult.onmessage({
      operationId: id,
      reply: { type: 'response', data },
    })
    return { id }
  })
  panel = mount(GitPanel, { props: { workspaceId: id, trusted: true } })
  await flushPromises()
  await panel.get('[data-testid="git-status"]').trigger('click')
  await flushPromises()
  await panel
    .findAll('button')
    .find((button) =>
      [button.text(), button.attributes('title')].includes(
        'Comparar selecionado',
      ),
    )!
    .trigger('click')
  await flushPromises()
  expect(mock.invoke).toHaveBeenCalledWith(
    'git_start',
    expect.objectContaining({
      request: { type: 'fileComparison', path: 'arquivo.php', scope: 'staged' },
    }),
  )
  expect(panel.text()).toContain('Arquivo ausente')
  expect(panel.text()).toContain('Presente (vazio)')
  expect(mock.create).toHaveBeenCalledWith(expect.anything(), '', '')
  await panel
    .findAll('button')
    .find((button) =>
      [button.text(), button.attributes('title')].includes(
        'Fechar comparação Git',
      ),
    )!
    .trigger('click')
  expect(mock.dispose).toHaveBeenCalledOnce()
})
it('oferece fetch, pull e push em workspace confiável', async () => {
  panel = mount(GitPanel, { props: { workspaceId: id, trusted: true } })
  await flushPromises()

  const fetch = panel.get('[data-testid="git-fetch"]')
  expect((fetch.element as HTMLButtonElement).disabled).toBe(false)

  await fetch.trigger('click')
  expect(panel.emitted('sync')).toEqual([['fetch']])

  const pull = panel.get('[data-testid="git-pull"]')
  const push = panel.get('[data-testid="git-push"]')
  expect((pull.element as HTMLButtonElement).disabled).toBe(false)
  expect((push.element as HTMLButtonElement).disabled).toBe(false)
  await pull.trigger('click')
  await push.trigger('click')
  expect(panel.emitted('sync')).toEqual([['fetch'], ['pull'], ['push']])
})
it('reflete a sincronização do rodapé e bloqueia ações no painel', async () => {
  panel = mount(GitPanel, {
    props: {
      workspaceId: id,
      trusted: true,
      syncFeedback: { kind: 'pull', state: 'loading' },
    },
  })
  await flushPromises()
  for (const kind of ['fetch', 'pull', 'push'])
    expect(
      panel.get(`[data-testid="git-${kind}"]`).attributes('disabled'),
    ).toBeDefined()
  expect(
    panel
      .get('[data-testid="git-pull"]')
      .find('[data-testid="git-sync-loading"]')
      .exists(),
  ).toBe(true)
  await panel.setProps({ syncFeedback: { kind: 'pull', state: 'success' } })
  expect(
    panel
      .get('[data-testid="git-pull"]')
      .find('[data-testid="git-sync-success"]')
      .exists(),
  ).toBe(true)
  expect(
    panel.get('[data-testid="git-push"]').attributes('disabled'),
  ).toBeUndefined()
})
it('cancela a operação ao trocar de arquivo e ignora resposta anterior', async () => {
  const channels: Array<{ onmessage: (event: unknown) => void }> = []
  let comparisonCount = 0
  mock.invoke.mockImplementation(async (command, args) => {
    if (command === 'operation_cancel') return
    if (command !== 'git_start') return
    if (args.request.type === 'status') {
      args.onResult.onmessage({
        operationId: id,
        reply: {
          type: 'response',
          data: {
            type: 'status',
            revision: 'observed-fixture',
            entries: [
              {
                index: ' ',
                worktree: 'M',
                path: 'primeiro.php',
                originalPath: null,
              },
              {
                index: ' ',
                worktree: 'M',
                path: 'segundo.php',
                originalPath: null,
              },
            ],
          },
        },
      })
      return { id }
    }
    if (args.request.type !== 'fileComparison') {
      // The side list and the graph load with the panel; this test is about comparisons.
      args.onResult.onmessage({
        operationId: id,
        reply: { type: 'response', data: { type: 'completed' } },
      })
      return { id }
    }
    channels.push(args.onResult)
    return { id: `comparison-${++comparisonCount}` }
  })
  panel = mount(GitPanel, { props: { workspaceId: id, trusted: true } })
  await flushPromises()
  await panel.get('[data-testid="git-status"]').trigger('click')
  await flushPromises()
  const buttons = panel
    .findAll('button')
    .filter((button) =>
      [button.text(), button.attributes('title')].includes(
        'Comparar não selecionado',
      ),
    )
  await buttons[0]!.trigger('click')
  await flushPromises()
  await buttons[1]!.trigger('click')
  await flushPromises()
  expect(mock.invoke).toHaveBeenCalledWith('operation_cancel', {
    workspaceId: id,
    operationId: 'comparison-1',
  })
  channels[0]!.onmessage({
    operationId: 'comparison-1',
    reply: {
      type: 'response',
      data: {
        type: 'fileComparison',
        path: 'primeiro.php',
        scope: 'unstaged',
        left: { state: 'absent', text: null, revision: null },
        right: { state: 'present', text: 'ANTIGO', revision: 'a' },
      },
    },
  })
  channels[1]!.onmessage({
    operationId: 'comparison-2',
    reply: {
      type: 'response',
      data: {
        type: 'fileComparison',
        path: 'segundo.php',
        scope: 'unstaged',
        left: { state: 'present', text: '\uFEFFum\r\n', revision: 'a' },
        right: { state: 'present', text: 'dois\n', revision: 'b' },
      },
    },
  })
  await flushPromises()
  expect(panel.text()).toContain('segundo.php')
  expect(panel.text()).toContain('com BOM UTF-8')
  expect(panel.text()).toContain('finais de linha CRLF')
  expect(mock.create).toHaveBeenCalledOnce()
  expect(mock.create).toHaveBeenCalledWith(
    expect.anything(),
    '\uFEFFum\r\n',
    'dois\n',
  )
  await panel.setProps({ trusted: false })
  expect(mock.dispose).toHaveBeenCalledOnce()
})

it('cancela início tardio após revogação de confiança e não apresenta conteúdo', async () => {
  let finishStart: ((operation: { id: string }) => void) | undefined
  let comparisonChannel: { onmessage: (event: unknown) => void } | undefined
  mock.invoke.mockImplementation(async (command, args) => {
    if (command === 'operation_cancel') return
    if (command !== 'git_start') return
    if (args.request.type === 'status') {
      args.onResult.onmessage({
        operationId: id,
        reply: {
          type: 'response',
          data: {
            type: 'status',
            revision: 'observed-fixture',
            entries: [
              {
                index: ' ',
                worktree: 'M',
                path: 'demo.php',
                originalPath: null,
              },
            ],
          },
        },
      })
      return { id }
    }
    comparisonChannel = args.onResult
    return await new Promise((resolve) => {
      finishStart = resolve
    })
  })
  panel = mount(GitPanel, { props: { workspaceId: id, trusted: true } })
  await flushPromises()
  await panel.get('[data-testid="git-status"]').trigger('click')
  await flushPromises()
  await panel
    .findAll('button')
    .find((button) =>
      [button.text(), button.attributes('title')].includes(
        'Comparar não selecionado',
      ),
    )!
    .trigger('click')
  await panel.setProps({ trusted: false })
  finishStart!({ id: 'late-operation' })
  await flushPromises()
  expect(mock.invoke).toHaveBeenCalledWith('operation_cancel', {
    workspaceId: id,
    operationId: 'late-operation',
  })
  comparisonChannel!.onmessage({
    operationId: 'late-operation',
    reply: {
      type: 'response',
      data: {
        type: 'fileComparison',
        path: 'demo.php',
        scope: 'unstaged',
        left: { state: 'absent', text: null, revision: null },
        right: { state: 'present', text: 'segredo', revision: 'a' },
      },
    },
  })
  await flushPromises()
  expect(mock.create).not.toHaveBeenCalled()
  expect(panel.text()).not.toContain('segredo')
})

it('apresenta erro estruturado quando comparação Git é recusada', async () => {
  mock.invoke.mockImplementation(async (command, args) => {
    if (command !== 'git_start') return
    args.onResult.onmessage({
      operationId: id,
      reply:
        args.request.type === 'status'
          ? {
              type: 'response',
              data: {
                type: 'status',
                revision: 'observed-fixture',
                entries: [
                  {
                    index: ' ',
                    worktree: 'M',
                    path: 'demo.php',
                    originalPath: null,
                  },
                ],
              },
            }
          : {
              type: 'error',
              data: {
                code: 'UNAUTHORIZED',
                message: 'Comparação indisponível.',
                mayHaveChanged: false,
              },
            },
    })
    return { id }
  })
  panel = mount(GitPanel, { props: { workspaceId: id, trusted: true } })
  await flushPromises()
  await panel.get('[data-testid="git-status"]').trigger('click')
  await flushPromises()
  await panel
    .findAll('button')
    .find((button) =>
      [button.text(), button.attributes('title')].includes(
        'Comparar não selecionado',
      ),
    )!
    .trigger('click')
  await flushPromises()
  expect(
    panel.get('[data-testid="git-file-comparison"] [role="alert"]').text(),
  ).toBe('Comparação indisponível.')
  expect(mock.create).not.toHaveBeenCalled()
})
afterEach(async () => {
  panel?.unmount()
  await flushPromises()
})
it('não executa Git ao montar ou sem confiança', async () => {
  panel = mount(GitPanel, { props: { workspaceId: id, trusted: false } })
  expect(mock.invoke).not.toHaveBeenCalled()
  expect(
    panel.get('[data-testid="git-status"]').attributes('disabled'),
  ).toBeDefined()
})
it('envia caminhos literais para staging e mostra diff como texto', async () => {
  const requests: GitRequest[] = []
  mock.invoke.mockImplementation(async (command, args) => {
    if (command === 'git_start') {
      requests.push(args.request)
      const data =
        args.request.type === 'status'
          ? {
              type: 'status',
              revision: 'observed-fixture',
              entries: [
                {
                  index: ' ',
                  worktree: 'M',
                  path: 'src/a.php',
                  originalPath: null,
                },
              ],
            }
          : args.request.type === 'diff'
            ? { type: 'diff', text: '+<script>data</script>' }
            : { type: 'completed' }
      args.onResult.onmessage({
        operationId: id,
        reply: { type: 'response', data },
      })
      return { id }
    }
  })
  panel = mount(GitPanel, { props: { workspaceId: id, trusted: true } })
  await flushPromises()
  await panel.get('[data-testid="git-status"]').trigger('click')
  await flushPromises()
  const stage = panel
    .findAll('button')
    .find((button) =>
      [button.text(), button.attributes('title')].includes(
        'Selecionar para commit',
      ),
    )!
  await stage.trigger('click')
  await flushPromises()
  expect(requests).toContainEqual({
    type: 'stageObserved',
    revision: 'observed-fixture',
    paths: ['src/a.php'],
  })
  await panel
    .findAll('button')
    .find((button) =>
      [button.text(), button.attributes('title')].includes(
        'Diff não selecionado',
      ),
    )!
    .trigger('click')
  await flushPromises()
  expect(panel.get('[data-testid="git-diff"]').text()).toBe(
    '+<script>data</script>',
  )
  expect(panel.find('script').exists()).toBe(false)
})
it('separa staged, unstaged, não rastreados e conflitos, atualizando após operações', async () => {
  const statusSnapshots = [
    [
      { index: 'M', worktree: 'M', path: 'both.php', originalPath: null },
      { index: '?', worktree: '?', path: 'new.php', originalPath: null },
      { index: 'U', worktree: 'U', path: 'conflict.php', originalPath: null },
    ],
    [
      { index: 'A', worktree: ' ', path: 'both.php', originalPath: null },
      { index: '?', worktree: '?', path: 'new.php', originalPath: null },
      { index: 'U', worktree: 'U', path: 'conflict.php', originalPath: null },
    ],
    [
      { index: ' ', worktree: 'M', path: 'both.php', originalPath: null },
      { index: '?', worktree: '?', path: 'new.php', originalPath: null },
      { index: 'U', worktree: 'U', path: 'conflict.php', originalPath: null },
    ],
  ]
  let statusCount = 0
  const requests: GitRequest[] = []
  mock.invoke.mockImplementation(async (command, args) => {
    if (command !== 'git_start') return
    requests.push(args.request)
    const data =
      args.request.type === 'status'
        ? {
            type: 'status',
            revision: 'observed-fixture',
            entries: statusSnapshots[statusCount++],
          }
        : { type: 'completed' }
    args.onResult.onmessage({
      operationId: id,
      reply: { type: 'response', data },
    })
    return { id }
  })
  panel = mount(GitPanel, { props: { workspaceId: id, trusted: true } })
  await flushPromises()
  expect(panel.get('[data-testid="git-staged-files"]').text()).toContain(
    'both.php',
  )
  expect(panel.get('[data-testid="git-unstaged-files"]').text()).toContain(
    'both.php',
  )
  expect(panel.get('[data-testid="git-untracked-files"]').text()).toContain(
    'new.php',
  )
  expect(panel.get('[data-testid="git-conflicts"]').text()).toContain(
    'conflict.php',
  )
  await panel.get('[data-testid="git-unstaged-files"] button').trigger('click')
  await flushPromises()
  expect(requests).toContainEqual({
    type: 'stageObserved',
    revision: 'observed-fixture',
    paths: ['both.php'],
  })
  expect(panel.get('[data-testid="git-staged-files"]').text()).toContain(
    'both.php',
  )
  expect(panel.get('[data-testid="git-unstaged-files"]').text()).not.toContain(
    'both.php',
  )
  await panel.get('[data-testid="git-staged-files"] button').trigger('click')
  await flushPromises()
  expect(requests).toContainEqual({
    type: 'unstageObserved',
    revision: 'observed-fixture',
    paths: ['both.php'],
  })
  expect(panel.get('[data-testid="git-unstaged-files"]').text()).toContain(
    'both.php',
  )
  expect(panel.get('[data-testid="git-staged-files"]').text()).not.toContain(
    'both.php',
  )
})
it('marca como desatualizado o status preservado após falha de atualização', async () => {
  let statusCount = 0
  mock.invoke.mockImplementation(async (command, args) => {
    if (command !== 'git_start') return
    statusCount++
    args.onResult.onmessage({
      operationId: id,
      reply:
        statusCount === 1
          ? {
              type: 'response',
              data: {
                type: 'status',
                revision: 'observed-fixture',
                entries: [
                  {
                    index: ' ',
                    worktree: 'M',
                    path: 'preserved.php',
                    originalPath: null,
                  },
                ],
              },
            }
          : {
              type: 'error',
              data: {
                code: 'TOOL_FAILED',
                message: 'Status indisponível.',
                mayHaveChanged: false,
              },
            },
    })
    return { id }
  })
  panel = mount(GitPanel, { props: { workspaceId: id, trusted: true } })
  await flushPromises()
  await panel.get('[data-testid="git-status"]').trigger('click')
  await flushPromises()
  await panel.get('[data-testid="git-status"]').trigger('click')
  await flushPromises()
  expect(panel.get('[data-testid="git-unstaged-files"]').text()).toContain(
    'preserved.php',
  )
  expect(panel.get('[role="alert"]').text()).toContain('desatualizado')
  expect(
    panel
      .get('[data-testid="git-unstaged-files"] button')
      .attributes('disabled'),
  ).toBeDefined()
})
it('marca como desatualizado se a atualização após stage falhar', async () => {
  let statusCount = 0
  mock.invoke.mockImplementation(async (command, args) => {
    if (command !== 'git_start') return
    const reply =
      args.request.type === 'status'
        ? statusCount++ === 0
          ? {
              type: 'response',
              data: {
                type: 'status',
                revision: 'observed-fixture',
                entries: [
                  {
                    index: ' ',
                    worktree: 'M',
                    path: 'changed.php',
                    originalPath: null,
                  },
                ],
              },
            }
          : {
              type: 'error',
              data: {
                code: 'TOOL_FAILED',
                message: 'Refresh falhou.',
                mayHaveChanged: false,
              },
            }
        : { type: 'response', data: { type: 'completed' } }
    args.onResult.onmessage({ operationId: id, reply })
    return { id }
  })
  panel = mount(GitPanel, { props: { workspaceId: id, trusted: true } })
  await flushPromises()
  await panel.get('[data-testid="git-status"]').trigger('click')
  await flushPromises()
  await panel.get('[data-testid="git-unstaged-files"] button').trigger('click')
  await flushPromises()
  expect(panel.get('[role="alert"]').text()).toContain('desatualizado')
  expect(
    panel
      .get('[data-testid="git-unstaged-files"] button')
      .attributes('disabled'),
  ).toBeDefined()
})
it('preserva o OID e a falha de sincronização no commit e push', async () => {
  const requests: GitRequest[] = []
  mock.invoke.mockImplementation(async (command, args) => {
    if (command === 'git_start') {
      requests.push(args.request)
      args.onResult.onmessage({
        operationId: id,
        reply: {
          type: 'response',
          data:
            args.request.type === 'commit'
              ? {
                  type: 'commit',
                  oid: 'a'.repeat(40),
                  pushError: {
                    message: 'push recusado',
                    code: 'TOOL_FAILED',
                    exitCode: 1,
                    mayHaveChanged: true,
                  },
                }
              : args.request.type === 'diff'
                ? { type: 'diff', text: '+alteração selecionada' }
                : {
                    type: 'status',
                    revision: 'observed-fixture',
                    entries: [
                      {
                        index: 'M',
                        worktree: ' ',
                        path: 'demo.php',
                        originalPath: null,
                      },
                    ],
                  },
        },
      })
      return { id }
    }
  })
  panel = mount(GitPanel, { props: { workspaceId: id, trusted: true } })
  await flushPromises()
  await panel
    .findAll('button')
    .find((button) =>
      [button.text(), button.attributes('title')].includes(
        'Selecionar remoto bare local…',
      ),
    )!
    .trigger('click')
  await panel.get('[data-testid="git-review-open"]').trigger('click')
  await flushPromises()
  // In a narrow panel the review sits in the centre column, so that tab is shown.
  expect(panel.get('.git-columns').attributes('data-tab')).toBe('center')
  await panel.get('textarea').setValue('revisado pelo usuário')
  await panel
    .findAll('button')
    .find((button) =>
      [button.text(), button.attributes('title')].includes(
        'Criar commit e enviar',
      ),
    )!
    .trigger('click')
  await flushPromises()
  expect(requests).toContainEqual({
    type: 'commit',
    message: 'revisado pelo usuário',
    push: true,
  })
  expect(panel.text()).toContain(
    'Commit aaaaaaaaaaaa criado localmente. Falha no push: push recusado',
  )
})

it('abre caminhos presentes no editor e identifica ausências e edições em memória', async () => {
  mock.invoke.mockImplementation(async (command, args) => {
    if (command !== 'git_start') return
    args.onResult.onmessage({
      operationId: id,
      reply: {
        type: 'response',
        data: {
          type: 'status',
          revision: 'observed-fixture',
          entries: [
            {
              index: 'M',
              worktree: 'M',
              path: 'src/demo.php',
              originalPath: null,
            },
            {
              index: 'D',
              worktree: ' ',
              path: 'src/removido.php',
              originalPath: null,
            },
          ],
        },
      },
    })
    return { id }
  })
  panel = mount(GitPanel, {
    props: { workspaceId: id, trusted: true, dirtyPaths: ['src/demo.php'] },
  })
  await panel.get('[data-testid="git-status"]').trigger('click')
  await flushPromises()
  const staged = panel.get('[data-testid="git-staged-files"]')
  expect(staged.text()).toContain('Edições não salvas')
  expect(staged.text()).toContain('Ausente no disco')
  expect(
    staged.find('[aria-label="Abrir src/removido.php no editor"]').exists(),
  ).toBe(false)
  await staged
    .get('[aria-label="Abrir src/demo.php no editor"]')
    .trigger('click')
  expect(panel.emitted('open')).toEqual([
    [{ workspaceId: id, path: 'src/demo.php', origin: 'git', focus: true }],
  ])
})

it('atualiza revisão alterada no disco e exige nova confirmação antes do commit local', async () => {
  const requests: GitRequest[] = []
  let diff = '+staged original'
  mock.invoke.mockImplementation(async (command, args) => {
    if (command !== 'git_start') return
    requests.push(args.request)
    const data =
      args.request.type === 'status'
        ? {
            type: 'status',
            revision: 'observed-fixture',
            entries: [
              {
                index: 'M',
                worktree: 'M',
                path: 'src/demo.php',
                originalPath: null,
              },
            ],
          }
        : args.request.type === 'diff'
          ? { type: 'diff', text: diff }
          : { type: 'commit', oid: 'b'.repeat(40), pushError: null }
    args.onResult.onmessage({
      operationId: id,
      reply: { type: 'response', data },
    })
    return { id }
  })
  panel = mount(GitPanel, {
    props: { workspaceId: id, trusted: true, dirtyPaths: ['src/demo.php'] },
  })
  await flushPromises()
  requests.length = 0
  await panel.get('[data-testid="git-review-open"]').trigger('click')
  await flushPromises()
  expect(requests).toEqual([{ type: 'status' }, { type: 'diff', staged: true }])
  expect(panel.get('[data-testid="git-review-diff"]').text()).toBe(
    '+staged original',
  )
  expect(panel.text()).toContain('Edições ainda em memória em src/demo.php')
  await panel.get('textarea').setValue('revisado')
  diff = '+staged posterior'
  await panel.get('form').trigger('submit')
  await flushPromises()
  expect(requests.filter(({ type }) => type === 'commit')).toEqual([])
  expect(panel.text()).toContain('Revise o diff atualizado')
  expect(panel.get('[data-testid="git-review-diff"]').text()).toBe(
    '+staged posterior',
  )
  await panel.get('form').trigger('submit')
  await flushPromises()
  expect(requests.filter(({ type }) => type === 'commit')).toEqual([
    { type: 'commit', message: 'revisado', push: false },
  ])
  expect(panel.text()).toContain('Commit bbbbbbbbbbbb criado localmente')
})
it('atende o pedido de branches do rodapé depois da leitura de status em andamento', async () => {
  let release: (() => void) | undefined
  mock.invoke.mockImplementation(async (command, args) => {
    if (command !== 'git_start') return
    const reply = (data: unknown) =>
      args.onResult.onmessage({
        operationId: id,
        reply: { type: 'response', data },
      })
    if (args.request.type === 'status')
      release = () =>
        reply({ type: 'status', revision: 'observed-fixture', entries: [] })
    else reply({ type: 'completed' })
    return { id }
  })
  panel = mount(GitPanel, { props: { workspaceId: id, trusted: true } })
  await flushPromises()
  ;(panel.vm as unknown as { openBranches: () => void }).openBranches()
  await flushPromises()
  expect(panel.find('[data-testid="git-branch-comparison"]').exists()).toBe(
    false,
  )
  release!()
  await flushPromises()
  expect(panel.find('[data-testid="git-branch-comparison"]').exists()).toBe(
    true,
  )
})

it('envia revisão observada e exige atualização após STALE', async () => {
  const requests: GitRequest[] = []
  mock.invoke.mockImplementation(async (command, args) => {
    if (command !== 'git_start') return
    requests.push(args.request)
    const response =
      args.request.type === 'status'
        ? {
            type: 'response',
            data: {
              type: 'status',
              revision: 'observed-revision',
              entries: [
                {
                  path: 'file.php',
                  index: ' ',
                  worktree: 'M',
                  originalPath: null,
                },
              ],
            },
          }
        : args.request.type === 'stageObserved'
          ? {
              type: 'error',
              data: {
                code: 'STALE',
                message: 'Seleção alterada. Atualize o status.',
                retryable: false,
              },
            }
          : { type: 'response', data: { type: 'completed' } }
    args.onResult.onmessage({ operationId: id, reply: response })
    return { id }
  })
  panel = mount(GitPanel, { props: { workspaceId: id, trusted: true } })
  await flushPromises()
  await panel
    .get('[aria-label="Selecionar file.php para commit"]')
    .trigger('click')
  await flushPromises()
  expect(requests).toContainEqual({
    type: 'stageObserved',
    paths: ['file.php'],
    revision: 'observed-revision',
  })
  expect(panel.text()).toContain('Seleção alterada')
  expect(
    panel
      .get('[aria-label="Selecionar file.php para commit"]')
      .attributes('disabled'),
  ).toBeDefined()
})
