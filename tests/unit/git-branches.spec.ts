import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import GitPanel from '../../src/modules/git/GitPanel.vue'
import type { GitEvent, GitRequest } from '../../src/shared/contracts/poc'

const mocks = vi.hoisted(() => ({ invoke: vi.fn(), create: vi.fn() }))
vi.mock('@tauri-apps/api/core', () => ({
  invoke: mocks.invoke,
  Channel: class {
    onmessage?: (event: unknown) => void
  },
}))
vi.mock('../../src/modules/editor/monaco', () => ({
  createReadOnlyComparison: mocks.create,
}))

interface Started {
  id: string
  request: GitRequest
  onResult: { onmessage: (event: GitEvent) => void }
}

const workspaceId = 'workspace-branches'
const starts: Started[] = []
let panel: ReturnType<typeof mount> | undefined
// The panel reads status, the side list and the graph when it opens; `starts` skips them.
let booting = true
async function settle() {
  await flushPromises()
  booting = false
}

function respond(operation: Started, data: unknown) {
  operation.onResult.onmessage({
    operationId: operation.id,
    reply: { type: 'response', data } as GitEvent['reply'],
  })
}

beforeEach(() => {
  starts.length = 0
  booting = true
  mocks.invoke.mockReset()
  mocks.create.mockReset().mockReturnValue({ dispose: vi.fn() })
  mocks.invoke.mockImplementation(
    (command: string, args: Record<string, unknown>) => {
      if (command === 'operation_cancel') return Promise.resolve()
      if (command !== 'git_start') return Promise.resolve()
      const request = args.request as GitRequest
      if (
        request.type === 'history' ||
        (booting &&
          (request.type === 'status' || request.type === 'localBranches'))
      ) {
        const data =
          request.type === 'status'
            ? { type: 'status', entries: [] }
            : request.type === 'localBranches'
              ? { type: 'localBranches', session: 'boot', branches: [] }
              : {
                  type: 'history',
                  headOid: null,
                  commits: [],
                  nextCursor: null,
                  limitReached: false,
                }
        ;(args.onResult as Started['onResult']).onmessage({
          operationId: 'panel',
          reply: { type: 'response', data } as GitEvent['reply'],
        })
        return Promise.resolve({ id: 'panel' })
      }
      const operation = {
        id: `operation-${starts.length + 1}`,
        request: args.request as GitRequest,
        onResult: args.onResult as Started['onResult'],
      }
      starts.push(operation)
      return Promise.resolve({ id: operation.id })
    },
  )
})

afterEach(() => {
  panel?.unmount()
  panel = undefined
})

it('lista branches locais e compara commits por IDs opacos, sem enviar refs ou OIDs', async () => {
  panel = mount(GitPanel, { props: { workspaceId, trusted: true } })
  await settle()
  await panel.get('[data-testid="git-branches-open"]').trigger('click')
  await flushPromises()
  expect(starts[0].request).toEqual({ type: 'localBranches' })
  respond(starts[0], {
    type: 'localBranches',
    session: 'a'.repeat(32),
    branches: [
      { id: 'b'.repeat(32), name: 'main', isHead: true },
      { id: 'c'.repeat(32), name: 'feature/example', isHead: false },
    ],
  })
  await flushPromises()

  await panel.get('[data-testid="git-branch-compare"]').trigger('click')
  await flushPromises()
  expect(starts[1].request).toEqual({
    type: 'compareBranches',
    session: 'a'.repeat(32),
    leftBranchId: 'b'.repeat(32),
    rightBranchId: 'c'.repeat(32),
  })
  respond(starts[1], {
    type: 'branchComparison',
    session: 'a'.repeat(32),
    comparisonId: 'd'.repeat(32),
    leftBranch: 'main',
    rightBranch: 'feature/example',
    files: [
      {
        id: 'e'.repeat(32),
        status: 'M',
        path: 'src/message.php',
        originalPath: null,
      },
    ],
    nextCursor: null,
  })
  await flushPromises()
  expect(panel.text()).toContain('main → feature/example')
  expect(panel.text()).toContain('src/message.php')

  await panel.find('[data-testid="git-commit-files"] button').trigger('click')
  await flushPromises()
  expect(starts[2].request).toEqual({
    type: 'compareBranchFile',
    session: 'a'.repeat(32),
    comparisonId: 'd'.repeat(32),
    fileId: 'e'.repeat(32),
  })
  respond(starts[2], {
    type: 'commitFileComparison',
    path: 'src/message.php',
    originalPath: null,
    left: { state: 'present', text: 'base\n', revision: 'blob-left' },
    right: { state: 'present', text: 'changed\n', revision: 'blob-right' },
  })
  await flushPromises()
  expect(mocks.create).toHaveBeenCalledWith(
    expect.anything(),
    'base\n',
    'changed\n',
  )
  const requests = starts.map((operation) => operation.request)
  expect(JSON.stringify(requests)).not.toContain('blob-left')
  expect(JSON.stringify(requests)).not.toContain('refs/heads')
  expect(JSON.stringify(requests)).not.toContain('leftOid')
})

it('mostra resumo e exige confirmação antes de criar branch por base opaca', async () => {
  panel = mount(GitPanel, { props: { workspaceId, trusted: true } })
  await settle()
  await panel.get('[data-testid="git-branches-open"]').trigger('click')
  await flushPromises()
  respond(starts[0], {
    type: 'localBranches',
    session: 'a'.repeat(32),
    branches: [
      { id: 'b'.repeat(32), name: 'main', isHead: true },
      { id: 'c'.repeat(32), name: 'feature/example', isHead: false },
    ],
  })
  await flushPromises()

  await panel
    .get('[data-testid="git-branch-create-name"]')
    .setValue('fix/preview')
  await panel.get('[data-testid="git-branch-create-preview"]').trigger('click')
  await flushPromises()
  expect(starts[1].request).toEqual({
    type: 'previewBranchCreate',
    session: 'a'.repeat(32),
    name: 'fix/preview',
    baseBranchId: 'b'.repeat(32),
  })
  respond(starts[1], {
    type: 'branchMutationPreview',
    session: 'a'.repeat(32),
    confirmationId: 'd'.repeat(32),
    kind: 'create',
    branchName: 'fix/preview',
    baseBranch: 'main',
    currentBranch: 'main',
    worktreeChangeCount: 1,
  })
  await flushPromises()
  expect(
    panel.get('[data-testid="git-branch-mutation-confirmation"]').text(),
  ).toContain('fix/preview')
  expect(panel.text()).toContain('Alterações existentes no worktree: 1')

  await panel
    .get('[data-testid="git-branch-mutation-confirm"]')
    .trigger('click')
  await flushPromises()
  expect(starts[2].request).toEqual({
    type: 'confirmBranchMutation',
    session: 'a'.repeat(32),
    confirmationId: 'd'.repeat(32),
  })
  respond(starts[2], {
    type: 'branchMutationResult',
    kind: 'create',
    branchName: 'fix/preview',
    headChanged: false,
  })
  await flushPromises()
  expect(starts[3].request).toEqual({ type: 'status' })
  expect(starts[4].request).toEqual({ type: 'localBranches' })
  respond(starts[3], { type: 'status', entries: [] })
  respond(starts[4], {
    type: 'localBranches',
    session: 'e'.repeat(32),
    branches: [
      { id: 'f'.repeat(32), name: 'fix/preview', isHead: false },
      { id: 'b'.repeat(32), name: 'main', isHead: true },
    ],
  })
  await flushPromises()
  expect(panel.text()).toContain(
    'Branch fix/preview criada sem trocar a branch atual.',
  )
  expect(
    JSON.stringify(starts.map((operation) => operation.request)),
  ).not.toContain('refs/heads')
})

it('permite cancelar a revisão de troca sem emitir a mutação', async () => {
  panel = mount(GitPanel, { props: { workspaceId, trusted: true } })
  await settle()
  await panel.get('[data-testid="git-branches-open"]').trigger('click')
  await flushPromises()
  respond(starts[0], {
    type: 'localBranches',
    session: 'a'.repeat(32),
    branches: [
      { id: 'b'.repeat(32), name: 'main', isHead: true },
      { id: 'c'.repeat(32), name: 'feature/example', isHead: false },
    ],
  })
  await flushPromises()
  await panel.get('[data-testid="git-branch-switch-preview"]').trigger('click')
  await flushPromises()
  expect(starts[1].request).toEqual({
    type: 'previewBranchSwitch',
    session: 'a'.repeat(32),
    targetBranchId: 'c'.repeat(32),
  })
  respond(starts[1], {
    type: 'branchMutationPreview',
    session: 'a'.repeat(32),
    confirmationId: 'd'.repeat(32),
    kind: 'switch',
    branchName: 'feature/example',
    baseBranch: null,
    currentBranch: 'main',
    worktreeChangeCount: 0,
  })
  await flushPromises()
  expect(panel.text()).toContain('nenhum stash ou descarte será feito')
  await panel
    .get('[data-testid="git-branch-mutation-confirmation"] button:last-child')
    .trigger('click')
  await flushPromises()
  expect(starts).toHaveLength(2)
})

it('descarta branches e token antigos quando a recarga após a troca falha', async () => {
  panel = mount(GitPanel, { props: { workspaceId, trusted: true } })
  await settle()
  await panel.get('[data-testid="git-branches-open"]').trigger('click')
  await flushPromises()
  respond(starts[0], {
    type: 'localBranches',
    session: 'a'.repeat(32),
    branches: [
      { id: 'b'.repeat(32), name: 'main', isHead: true },
      { id: 'c'.repeat(32), name: 'feature/example', isHead: false },
    ],
  })
  await flushPromises()
  await panel.get('[data-testid="git-branch-switch-preview"]').trigger('click')
  await flushPromises()
  respond(starts[1], {
    type: 'branchMutationPreview',
    session: 'a'.repeat(32),
    confirmationId: 'd'.repeat(32),
    kind: 'switch',
    branchName: 'feature/example',
    baseBranch: null,
    currentBranch: 'main',
    worktreeChangeCount: 0,
  })
  await flushPromises()
  await panel
    .get('[data-testid="git-branch-mutation-confirm"]')
    .trigger('click')
  await flushPromises()
  respond(starts[2], {
    type: 'branchMutationResult',
    kind: 'switch',
    branchName: 'feature/example',
    headChanged: true,
  })
  await flushPromises()
  expect(starts[4].request).toEqual({ type: 'localBranches' })
  starts[4].onResult.onmessage({
    operationId: starts[4].id,
    reply: {
      type: 'error',
      data: {
        code: 'TOOL_FAILED',
        exitCode: null,
        message:
          'O repositório Git mudou durante a comparação. Atualize e tente novamente.',
        retryable: true,
      },
    } as GitEvent['reply'],
  })
  respond(starts[3], { type: 'status', entries: [] })
  await flushPromises()

  const comparison = panel.get('[data-testid="git-branch-comparison"]')
  expect(comparison.text()).toContain('Atualize e tente novamente.')
  expect(comparison.text()).not.toContain('(atual)')
  expect(comparison.text()).not.toContain('Nenhuma branch local disponível.')
  expect(panel.find('[data-testid="git-branch-switch-preview"]').exists()).toBe(
    false,
  )
  expect(
    comparison.get('fieldset.branch-actions').attributes('disabled'),
  ).toBeDefined()
  expect(starts).toHaveLength(5)

  await comparison
    .findAll('button')
    .find((button) =>
      [button.text(), button.attributes('title')].includes(
        'Atualizar branches',
      ),
    )!
    .trigger('click')
  await flushPromises()
  expect(starts[5].request).toEqual({ type: 'localBranches' })
})

it('não abre a consulta de branches para workspace sem confiança e descarta ao fechar', async () => {
  panel = mount(GitPanel, { props: { workspaceId, trusted: false } })
  expect(
    panel.get('[data-testid="git-branches-open"]').attributes('disabled'),
  ).toBeDefined()
  await panel.setProps({ trusted: true })
  await settle()
  await panel.get('[data-testid="git-branches-open"]').trigger('click')
  await flushPromises()
  respond(starts[0], {
    type: 'localBranches',
    session: 'a'.repeat(32),
    branches: [],
  })
  await flushPromises()
  expect(panel.text()).toContain('Nenhuma branch local disponível.')
  await panel
    .findAll('[data-testid="git-branch-comparison"] button')
    .find((button) =>
      [button.text(), button.attributes('title')].includes('Fechar branches'),
    )!
    .trigger('click')
  expect(panel.find('[data-testid="git-branch-comparison"]').exists()).toBe(
    false,
  )
})

it('mostra os três estágios opacos e pede confirmação antes de resolver', async () => {
  panel = mount(GitPanel, { props: { workspaceId, trusted: true } })
  await settle()
  await panel.get('[data-testid="git-conflicts-open"]').trigger('click')
  await flushPromises()
  respond(starts[0], {
    type: 'localBranches',
    session: 'a'.repeat(32),
    branches: [{ id: 'b'.repeat(32), name: 'main', isHead: true }],
  })
  await flushPromises()
  expect(starts[1].request).toEqual({
    type: 'localConflicts',
    session: 'a'.repeat(32),
  })
  respond(starts[1], {
    type: 'localConflicts',
    session: 'a'.repeat(32),
    conflicts: [
      {
        id: 'c'.repeat(32),
        path: 'src/message.txt',
        byteCount: 32,
        supported: true,
        reason: null,
      },
    ],
  })
  await flushPromises()
  respond(starts[2], { type: 'conflictRecoveries', recoveries: [] })
  await flushPromises()
  await panel.get('[data-testid="git-conflict-list"] button').trigger('click')
  await flushPromises()

  const stages = [
    ['base', 'base text\n'],
    ['ours', 'local text\n'],
    ['theirs', 'incoming text\n'],
  ] as const
  for (const [index, [side, text]] of stages.entries()) {
    expect(starts[index + 3].request).toEqual({
      type: 'readConflictSide',
      session: 'a'.repeat(32),
      conflictId: 'c'.repeat(32),
      side,
    })
    respond(starts[index + 3], {
      type: 'conflictSide',
      conflictId: 'c'.repeat(32),
      side,
      text,
    })
    await flushPromises()
  }
  expect(panel.text()).toContain('incoming text')
  await panel
    .get('[data-testid="git-conflict-editor"] textarea')
    .setValue('merged result\n')
  await panel.get('[data-testid="git-conflict-editor"] button').trigger('click')
  await flushPromises()
  expect(starts[6].request).toEqual({
    type: 'previewConflictResolution',
    session: 'a'.repeat(32),
    conflictId: 'c'.repeat(32),
    resolvedText: 'merged result\n',
  })
  respond(starts[6], {
    type: 'conflictResolutionPreview',
    session: 'a'.repeat(32),
    confirmationId: 'd'.repeat(32),
    path: 'src/message.txt',
    byteCount: 14,
  })
  await flushPromises()
  expect(panel.find('[data-testid="git-conflict-confirmation"]').exists()).toBe(
    true,
  )
  await panel.get('[data-testid="git-conflict-confirm"]').trigger('click')
  await flushPromises()
  expect(starts[7].request).toEqual({
    type: 'confirmConflictResolution',
    session: 'a'.repeat(32),
    confirmationId: 'd'.repeat(32),
  })
  respond(starts[7], {
    type: 'conflictResolutionResult',
    path: 'src/message.txt',
  })
  await flushPromises()
  expect(
    JSON.stringify(starts.map((operation) => operation.request)),
  ).not.toContain('refs/heads')
})

it('expõe recuperação pendente e envia somente seu identificador opaco', async () => {
  panel = mount(GitPanel, { props: { workspaceId, trusted: true } })
  await settle()
  await panel.get('[data-testid="git-conflicts-open"]').trigger('click')
  await flushPromises()
  respond(starts[0], {
    type: 'localBranches',
    session: 'a'.repeat(32),
    branches: [],
  })
  await flushPromises()
  respond(starts[1], {
    type: 'localConflicts',
    session: 'a'.repeat(32),
    conflicts: [],
  })
  await flushPromises()
  respond(starts[2], {
    type: 'conflictRecoveries',
    recoveries: [
      {
        id: 'b'.repeat(32),
        path: 'src/message.txt',
        committed: false,
      },
    ],
  })
  await flushPromises()
  expect(panel.text()).toContain('Recuperação pendente')
  await panel
    .get('[data-testid="git-conflict-resolution"] button')
    .trigger('click')
  await flushPromises()
  expect(starts[3].request).toEqual({
    type: 'recoverConflict',
    recoveryId: 'b'.repeat(32),
  })
  respond(starts[3], { type: 'completed' })
  await flushPromises()
  expect(starts[4].request).toEqual({ type: 'localBranches' })
})

it('lista branches na coluna lateral, preseleciona a escolhida e delega a sincronização', async () => {
  panel = mount(GitPanel, { props: { workspaceId, trusted: true } })
  await settle()
  await panel.get('[data-testid="git-status"]').trigger('click')
  await flushPromises()
  respond(starts[0], { type: 'status', entries: [] })
  await flushPromises()
  expect(starts[1].request).toEqual({ type: 'localBranches' })
  const branches = [
    { id: 'b'.repeat(32), name: 'main', isHead: true },
    { id: 'c'.repeat(32), name: 'feature/example', isHead: false },
  ]
  respond(starts[1], {
    type: 'localBranches',
    session: 'a'.repeat(32),
    branches,
  })
  await flushPromises()
  const list = panel.get('[data-testid="git-branch-list"]')
  expect(list.get('[aria-current="true"]').text()).toContain('main')
  await list
    .findAll('button')
    .find((button) => button.text().includes('feature/example'))!
    .trigger('click')
  await flushPromises()
  respond(starts[2], {
    type: 'localBranches',
    session: 'd'.repeat(32),
    branches,
  })
  await flushPromises()
  const right = panel.get<HTMLSelectElement>('[data-testid="git-branch-right"]')
  expect(right.element.value).toBe('c'.repeat(32))
  const left = panel.get<HTMLSelectElement>('[data-testid="git-branch-left"]')
  expect(left.element.value).toBe('b'.repeat(32))
  await panel.get('[data-testid="git-pull"]').trigger('click')
  await panel.get('[data-testid="git-push"]').trigger('click')
  expect(panel.emitted('sync')).toEqual([['pull'], ['push']])
})
