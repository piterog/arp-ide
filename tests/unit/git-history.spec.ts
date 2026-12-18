import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import GitPanel from '../../src/modules/git/GitPanel.vue'
import type {
  GitEvent,
  GitHistoryCommit,
  GitHistoryPage,
  GitRequest,
} from '../../src/shared/contracts/poc'

const invoke = vi.hoisted(() => vi.fn())
vi.mock('@tauri-apps/api/core', () => ({ invoke, Channel: class {} }))

const workspaceId = 'workspace-history'
const head = '1'.repeat(40)
const parent = '2'.repeat(40)
const merged = '3'.repeat(40)
const panelSelector = '[data-testid="git-history"]'
const opener = '[data-testid="git-history-open"]'

interface Started {
  id: string
  workspaceId: string
  request: GitRequest
  onResult: { onmessage: (event: GitEvent) => void }
  finish: () => void
}
let starts: Started[]
let panel: ReturnType<typeof mount> | undefined
let holdStart: boolean

function respond(
  operation: Started,
  reply: GitEvent['reply'],
  operationId = operation.id,
) {
  operation.onResult.onmessage({ operationId, reply })
}

function commit(
  oid: string,
  parents: string[],
  subject: string,
  shallowBoundary = false,
): GitHistoryCommit {
  return {
    oid,
    parents,
    subject,
    author: 'Autora de demonstração',
    authoredAt: 1760000000,
    shallowBoundary,
  }
}

function sendPage(operation: Started, data: Partial<GitHistoryPage> = {}) {
  respond(operation, {
    type: 'response',
    data: {
      type: 'history',
      headOid: head,
      commits: [],
      nextCursor: null,
      limitReached: false,
      ...data,
    },
  })
}

function mountGit(trusted = true) {
  panel = mount(GitPanel, { props: { workspaceId, trusted } })
  return panel
}

beforeEach(() => {
  starts = []
  holdStart = false
  invoke.mockReset()
  invoke.mockImplementation((command, args) => {
    if (command !== 'git_start') return Promise.resolve()
    // The panel reads status and branches when it opens; `starts` keeps only the history calls.
    if (
      args.request.type === 'status' ||
      args.request.type === 'localBranches'
    ) {
      const data =
        args.request.type === 'status'
          ? { type: 'status', entries: [] }
          : { type: 'localBranches', session: 's', branches: [] }
      args.onResult.onmessage({
        operationId: 'panel',
        reply: { type: 'response', data },
      })
      return Promise.resolve({ id: 'panel' })
    }
    return new Promise((resolve) => {
      const id = `operation-${starts.length + 1}`
      const operation: Started = { ...args, id, finish: () => resolve({ id }) }
      starts.push(operation)
      if (!holdStart || operation.request.type !== 'history') operation.finish()
    })
  })
})

afterEach(() => {
  panel?.unmount()
  panel = undefined
})

it('carrega sob demanda e mostra pais de merge e a fronteira rasa entre páginas', async () => {
  const wrapper = mountGit(false)
  expect(wrapper.get(opener).attributes('disabled')).toBeDefined()
  expect(starts).toHaveLength(0)
  await wrapper.setProps({ trusted: true })
  await wrapper.get(opener).trigger('click')
  expect(starts[0].request).toEqual({ type: 'history' })
  sendPage(starts[0], {
    commits: [
      commit(head, [parent, merged], '<em>Merge</em>'),
      commit(merged, [], 'Branch'),
    ],
    nextCursor: 'cursor-1',
  })
  await flushPromises()
  const history = wrapper.get(panelSelector)
  expect(history.text()).toContain('Página 1')
  expect(history.text()).toContain('<em>Merge</em>')
  expect(history.find('em').exists()).toBe(false)
  const [merge] = history.findAll('.commit-row')
  expect(merge.get('[aria-label="Commits pais"]').text()).toContain(parent)
  expect(merge.get('[aria-label="Commits pais"]').text()).toContain(merged)
  expect(merge.findAll('svg line')).toHaveLength(2)
  expect(merge.text()).toContain('Pais fora desta página')

  await history
    .findAll('button')
    .find((button) =>
      [button.text(), button.attributes('title')].includes('Próxima página'),
    )!
    .trigger('click')
  expect(starts[1].request).toEqual({ type: 'history', cursor: 'cursor-1' })
  sendPage(starts[1], {
    commits: [commit(parent, ['4'.repeat(40)], 'Raso', true)],
  })
  await flushPromises()
  expect(history.text()).toContain('Página 2')
  expect(history.text()).toContain('Limite do clone raso')
  expect(history.text()).not.toContain('Próxima página')
  expect(history.get('svg line').attributes('y1')).toBe('0')
  expect(history.get('svg line').attributes('y2')).toBe('12')
})

it('apresenta histórico vazio e a falha do backend após atualizar', async () => {
  const wrapper = mountGit()
  await wrapper.get(opener).trigger('click')
  sendPage(starts[0], { headOid: null })
  await flushPromises()
  const history = wrapper.get(panelSelector)
  expect(history.text()).toContain('O repositório ainda não tem commits.')
  await history.get('button').trigger('click')
  respond(starts[1], {
    type: 'error',
    data: {
      code: 'TOOL_FAILED',
      message: 'Isolamento Git indisponível.',
      exitCode: null,
      mayHaveChanged: false,
    },
  })
  await flushPromises()
  expect(history.get('[role="alert"]').text()).toBe(
    'Isolamento Git indisponível.',
  )
  expect(history.text()).not.toContain('ainda não tem commits')
})

it('preserva a página atual se uma resposta seguinte apontar para outro HEAD', async () => {
  const wrapper = mountGit()
  await wrapper.get(opener).trigger('click')
  sendPage(starts[0], {
    commits: [commit(head, [parent], 'Página original')],
    nextCursor: 'cursor-1',
  })
  await flushPromises()
  const history = wrapper.get(panelSelector)
  await history
    .findAll('button')
    .find((button) =>
      [button.text(), button.attributes('title')].includes('Próxima página'),
    )!
    .trigger('click')
  sendPage(starts[1], {
    headOid: merged,
    commits: [commit(merged, [], 'HEAD divergente')],
    nextCursor: 'cursor-2',
  })
  await flushPromises()
  expect(history.get('[role="alert"]').text()).toContain('O HEAD mudou')
  expect(history.text()).toContain('Página original')
  expect(history.text()).not.toContain('HEAD divergente')
  expect(starts.slice(2).map((operation) => operation.request)).toEqual([
    { type: 'historyDismiss', cursor: 'cursor-2' },
    { type: 'historyDismiss', cursor: 'cursor-1' },
  ])
})

it('descarta uma resposta de outra operação sem encerrar o cursor alheio', async () => {
  const wrapper = mountGit()
  await wrapper.get(opener).trigger('click')
  respond(
    starts[0],
    {
      type: 'response',
      data: {
        type: 'history',
        headOid: head,
        commits: [commit(head, [parent], 'Operação alheia')],
        nextCursor: 'foreign-cursor',
        limitReached: false,
      },
    },
    'foreign-operation',
  )
  await flushPromises()
  const history = wrapper.get(panelSelector)
  expect(history.get('[role="alert"]').text()).toContain('outra operação')
  expect(history.text()).not.toContain('Operação alheia')
  expect(starts).toHaveLength(1)
  expect(invoke).toHaveBeenCalledWith('operation_cancel', {
    workspaceId,
    operationId: starts[0].id,
  })
})

it('cancela o início tardio após fechar e descarta o cursor da resposta antiga', async () => {
  holdStart = true
  const wrapper = mountGit()
  await wrapper.get(opener).trigger('click')
  const previous = starts[0]
  await wrapper
    .get(panelSelector)
    .findAll('button')
    .find((button) => button.text() === 'Fechar histórico')!
    .trigger('click')
  expect(wrapper.find(panelSelector).exists()).toBe(false)
  previous.finish()
  await flushPromises()
  expect(invoke).toHaveBeenCalledWith('operation_cancel', {
    workspaceId,
    operationId: previous.id,
  })
  sendPage(previous, {
    commits: [commit(head, [], 'Resultado tardio')],
    nextCursor: 'old-cursor',
  })
  await flushPromises()
  expect(starts[1].request).toEqual({
    type: 'historyDismiss',
    cursor: 'old-cursor',
  })
  respond(starts[1], { type: 'response', data: { type: 'completed' } })
  expect(wrapper.text()).not.toContain('Resultado tardio')
})

it('cancela ao atualizar e usa apenas o resultado da nova leitura', async () => {
  const wrapper = mountGit()
  await wrapper.get(opener).trigger('click')
  await flushPromises()
  const history = wrapper.get(panelSelector)
  await history.get('button').trigger('click')
  expect(invoke).toHaveBeenCalledWith('operation_cancel', {
    workspaceId,
    operationId: starts[0].id,
  })
  sendPage(starts[0], { commits: [commit(head, [], 'Resultado antigo')] })
  sendPage(starts[1], {
    commits: [commit(head, [], 'Resultado atual')],
    limitReached: true,
  })
  await flushPromises()
  expect(history.text()).not.toContain('Resultado antigo')
  expect(history.text()).toContain('Resultado atual')
  expect(history.text()).toContain('limite de 10.000 commits')
})

it('descarta cursor no fechamento e mostra falha de encerramento no painel Git', async () => {
  const wrapper = mountGit()
  await wrapper.get(opener).trigger('click')
  sendPage(starts[0], {
    commits: [commit(head, [parent], 'Primeiro')],
    nextCursor: 'first-cursor',
  })
  await flushPromises()
  await wrapper
    .get(panelSelector)
    .findAll('button')
    .find((button) => button.text() === 'Fechar histórico')!
    .trigger('click')
  expect(starts[1].request).toEqual({
    type: 'historyDismiss',
    cursor: 'first-cursor',
  })
  respond(starts[1], {
    type: 'error',
    data: {
      code: 'CLEANUP_FAILED',
      message: 'Sessão indisponível.',
      exitCode: null,
      mayHaveChanged: false,
    },
  })
  await flushPromises()
  expect(wrapper.text()).toContain(
    'Falha ao encerrar a sessão de histórico: Sessão indisponível.',
  )
})

it('vincula o cancelamento ao workspace original durante troca e revogação', async () => {
  const wrapper = mountGit()
  await wrapper.get(opener).trigger('click')
  await flushPromises()
  await wrapper.setProps({ workspaceId: 'new-workspace' })
  expect(invoke).toHaveBeenCalledWith('operation_cancel', {
    workspaceId,
    operationId: starts[0].id,
  })
  await flushPromises()
  // The graph reopens for the new workspace, with its own operation.
  expect(starts[1].workspaceId).toBe('new-workspace')
  await wrapper.setProps({ trusted: false })
  expect(wrapper.find(panelSelector).exists()).toBe(false)
  expect(invoke).toHaveBeenCalledWith('operation_cancel', {
    workspaceId: 'new-workspace',
    operationId: starts[1].id,
  })
  respond(starts[1], {
    type: 'error',
    data: {
      code: 'CLEANUP_FAILED',
      message: 'Falha após revogação.',
      exitCode: null,
      mayHaveChanged: false,
    },
  })
  await flushPromises()
  expect(wrapper.text()).not.toContain('Falha após revogação.')
})
