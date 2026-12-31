import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import { nextTick } from 'vue'
import GitStatusBar from '../../src/modules/git/GitStatusBar.vue'
import type { GitEvent, GitRequest } from '../../src/shared/contracts/poc'

const mocks = vi.hoisted(() => ({
  invoke: vi.fn(),
  watch: vi.fn(),
  stop: vi.fn(),
}))
vi.mock('@tauri-apps/api/core', () => ({
  invoke: mocks.invoke,
  Channel: class {
    onmessage?: (event: unknown) => void
  },
}))
vi.mock('../../src/modules/search/watch', () => ({
  watchGitIndex: mocks.watch,
}))

interface Started {
  id: string
  request: GitRequest
  onResult: { onmessage: (event: GitEvent) => void }
}

const starts: Started[] = []
let bar: ReturnType<typeof mount> | undefined

function reply(operation: Started, reply: GitEvent['reply']) {
  operation.onResult.onmessage({ operationId: operation.id, reply })
}
function head(
  operation: Started,
  branch: string | null,
  upstream: string | null,
) {
  reply(operation, {
    type: 'response',
    data: { type: 'head', branch, upstream },
  })
}

beforeEach(() => {
  starts.length = 0
  mocks.invoke.mockReset()
  mocks.stop.mockReset()
  mocks.watch.mockReset().mockReturnValue(mocks.stop)
  mocks.invoke.mockImplementation(
    (command: string, args: Record<string, unknown>) => {
      if (command !== 'git_start') return Promise.resolve()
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
  bar?.unmount()
  bar = undefined
  vi.useRealTimers()
})

it('mostra a branch, sincroniza com o upstream e atualiza depois', async () => {
  bar = mount(GitStatusBar, { props: { workspaceId: 'w1' } })
  await flushPromises()
  expect(starts[0].request).toEqual({ type: 'head' })
  head(starts[0], 'main', 'origin/main')
  await flushPromises()
  expect(bar.get('[data-testid="git-status-branch"]').text()).toBe('⎇ main')

  await bar.get('[data-testid="git-status-push"]').trigger('click')
  await flushPromises()
  expect(starts[1].request).toEqual({ type: 'pushUpstream' })
  expect(
    bar.get('[data-testid="git-status-pull"]').attributes('disabled'),
  ).toBeDefined()
  expect(
    bar
      .get('[data-testid="git-status-push"]')
      .find('[data-testid="git-sync-loading"]')
      .exists(),
  ).toBe(true)
  expect(bar.find('[data-testid="git-status-message"]').exists()).toBe(false)
  await bar.get('[data-testid="git-status-cancel"]').trigger('click')
  expect(mocks.invoke).toHaveBeenCalledWith('operation_cancel', {
    workspaceId: 'w1',
    operationId: 'operation-2',
  })
  reply(starts[1], { type: 'response', data: { type: 'completed' } })
  await flushPromises()
  expect(
    bar
      .get('[data-testid="git-status-push"]')
      .find('[data-testid="git-sync-success"]')
      .exists(),
  ).toBe(true)
  expect(bar.get('[aria-live="polite"]').text()).toBe('Push concluído.')
  expect(bar.emitted('synced')).toHaveLength(1)
  expect(starts[2].request).toEqual({ type: 'head' })

  await bar.get('[data-testid="git-status-branch"]').trigger('click')
  expect(bar.emitted('branches')).toHaveLength(1)
})

it('executa fetch e informa reescrita de referência remota', async () => {
  bar = mount(GitStatusBar, { props: { workspaceId: 'w1' } })
  await flushPromises()
  head(starts[0], 'main', 'origin/main')
  await flushPromises()
  const fetch = bar.get('[data-testid="git-status-fetch"]')
  expect(fetch.attributes('disabled')).toBeUndefined()
  expect(fetch.attributes('title')).toBe('Fetch de origin/main')
  await fetch.trigger('click')
  await flushPromises()
  expect(starts[1].request).toEqual({ type: 'fetchUpstream' })
  reply(starts[1], {
    type: 'response',
    data: { type: 'fetchCompleted', forced: true },
  })
  await flushPromises()
  expect(bar.get('[data-testid="git-status-message"]').text()).toContain(
    'reescrita de histórico',
  )
  expect(bar.emitted('synced')).toHaveLength(1)
})

it('mostra check por três segundos, anima a saída e limpa o estado', async () => {
  bar = mount(GitStatusBar, { props: { workspaceId: 'w1' } })
  await flushPromises()
  head(starts[0], 'main', 'origin/main')
  await flushPromises()
  await bar.get('[data-testid="git-status-push"]').trigger('click')
  await flushPromises()
  vi.useFakeTimers()
  reply(starts[1], { type: 'response', data: { type: 'completed' } })
  await flushPromises()
  expect(bar.get('[data-testid="git-sync-success"]').classes()).not.toContain(
    'git-sync-leaving',
  )
  vi.advanceTimersByTime(2999)
  await nextTick()
  expect(bar.get('[data-testid="git-sync-success"]').classes()).not.toContain(
    'git-sync-leaving',
  )
  vi.advanceTimersByTime(1)
  await nextTick()
  expect(bar.get('[data-testid="git-sync-success"]').classes()).toContain(
    'git-sync-leaving',
  )
  vi.advanceTimersByTime(300)
  await nextTick()
  expect(bar.find('[data-testid="git-sync-success"]').exists()).toBe(false)
})

it('substitui check anterior pelo loading da próxima ação e bloqueia as demais', async () => {
  bar = mount(GitStatusBar, { props: { workspaceId: 'w1' } })
  await flushPromises()
  head(starts[0], 'main', 'origin/main')
  await flushPromises()
  await bar.get('[data-testid="git-status-push"]').trigger('click')
  await flushPromises()
  vi.useFakeTimers()
  reply(starts[1], { type: 'response', data: { type: 'completed' } })
  await flushPromises()
  expect(bar.find('[data-testid="git-sync-success"]').exists()).toBe(true)
  await bar.get('[data-testid="git-status-fetch"]').trigger('click')
  await flushPromises()
  expect(bar.find('[data-testid="git-sync-success"]').exists()).toBe(false)
  expect(
    bar
      .get('[data-testid="git-status-fetch"]')
      .find('[data-testid="git-sync-loading"]')
      .exists(),
  ).toBe(true)
  for (const kind of ['fetch', 'pull', 'push'])
    expect(
      bar.get(`[data-testid="git-status-${kind}"]`).attributes('disabled'),
    ).toBeDefined()
  expect(
    bar.get('[data-testid="git-status-branch"]').attributes('disabled'),
  ).toBeDefined()
  expect(bar.emitted('feedback')?.at(-1)).toEqual([
    { kind: 'fetch', state: 'loading' },
  ])
  vi.advanceTimersByTime(4000)
  await nextTick()
  expect(
    bar
      .get('[data-testid="git-status-fetch"]')
      .find('[data-testid="git-sync-loading"]')
      .exists(),
  ).toBe(true)
})

it('não exibe sucesso para resposta incompatível da operação', async () => {
  bar = mount(GitStatusBar, { props: { workspaceId: 'w1' } })
  await flushPromises()
  head(starts[0], 'main', 'origin/main')
  await flushPromises()
  await bar.get('[data-testid="git-status-push"]').trigger('click')
  await flushPromises()
  reply(starts[1], {
    type: 'response',
    data: { type: 'head', branch: 'main', upstream: 'origin/main' },
  })
  await flushPromises()
  expect(bar.find('[data-testid="git-sync-success"]').exists()).toBe(false)
  expect(bar.get('[role="alert"]').text()).toContain('Resposta Git inválida')
})

it('bloqueia sincronização enquanto o painel executa outra operação', async () => {
  bar = mount(GitStatusBar, { props: { workspaceId: 'w1', panelBusy: true } })
  await flushPromises()
  head(starts[0], 'main', 'origin/main')
  await flushPromises()
  expect(
    bar.get('[data-testid="git-status-push"]').attributes('disabled'),
  ).toBeDefined()
  await bar.get('[data-testid="git-status-push"]').trigger('click')
  expect(starts).toHaveLength(1)
  await bar.setProps({ panelBusy: false })
  expect(
    bar.get('[data-testid="git-status-push"]').attributes('disabled'),
  ).toBeUndefined()
})

it('mantém Pull disponível e apresenta seu resultado', async () => {
  bar = mount(GitStatusBar, { props: { workspaceId: 'w1' } })
  await flushPromises()
  head(starts[0], 'main', 'origin/main')
  await flushPromises()
  const pull = bar.get('[data-testid="git-status-pull"]')
  expect(pull.attributes('disabled')).toBeUndefined()
  await pull.trigger('click')
  await flushPromises()
  expect(starts[1].request).toEqual({ type: 'pullUpstream' })
  reply(starts[1], { type: 'response', data: { type: 'completed' } })
  await flushPromises()
  expect(pull.find('[data-testid="git-sync-success"]').exists()).toBe(true)
  expect(bar.get('[aria-live="polite"]').text()).toBe('Pull concluído.')
  expect(bar.emitted('synced')).toHaveLength(1)
})

it('explica a falta de upstream, o HEAD destacado e falhas do remoto', async () => {
  bar = mount(GitStatusBar, { props: { workspaceId: 'w1' } })
  await flushPromises()
  head(starts[0], 'solo', null)
  await flushPromises()
  const pull = bar.get('[data-testid="git-status-pull"]')
  expect(pull.attributes('disabled')).toBeDefined()
  expect(pull.attributes('title')).toBe('A branch atual não tem upstream')

  const [, changed] = mocks.watch.mock.calls[0] as [string, () => void]
  changed()
  await flushPromises()
  head(starts[1], 'main', 'origin/main')
  await flushPromises()
  expect(bar.get('[data-testid="git-status-branch"]').text()).toBe('⎇ main')

  await bar.get('[data-testid="git-status-pull"]').trigger('click')
  await flushPromises()
  reply(starts[2], {
    type: 'error',
    data: {
      code: 'TOOL_FAILED',
      message:
        'O remoto recusou a autenticação. Verifique o agente SSH.\nPermission denied (publickey).',
      retryable: true,
      exitCode: 1,
    },
  } as GitEvent['reply'])
  await flushPromises()
  const alert = bar.get('[role="alert"]')
  expect(bar.find('[data-testid="git-sync-success"]').exists()).toBe(false)
  expect(bar.find('[data-testid="git-sync-loading"]').exists()).toBe(false)
  expect(alert.text()).toBe(
    'O remoto recusou a autenticação. Verifique o agente SSH.',
  )
  expect(alert.attributes('title')).toContain('Permission denied')
  expect(starts[3].request).toEqual({ type: 'head' })
  head(starts[3], 'main', 'origin/main')
  await flushPromises()

  changed()
  await flushPromises()
  head(starts[4], null, null)
  await flushPromises()
  expect(bar.get('[data-testid="git-status-branch"]').text()).toBe(
    '⎇ HEAD destacado',
  )
})

it('some quando a pasta não é um repositório e para de vigiar ao desmontar', async () => {
  bar = mount(GitStatusBar, { props: { workspaceId: 'w1' } })
  await flushPromises()
  reply(starts[0], {
    type: 'error',
    data: { code: 'NOT_REPOSITORY', message: 'x', retryable: false },
  } as GitEvent['reply'])
  await flushPromises()
  expect(bar.find('[data-testid="git-status-bar"]').exists()).toBe(false)
  bar.unmount()
  bar = undefined
  expect(mocks.stop).toHaveBeenCalled()
})

for (const code of ['STALE', 'UNTRUSTED', 'UNAUTHORIZED']) {
  it(`descarta sucesso e libera loading após ${code}`, async () => {
    bar = mount(GitStatusBar, { props: { workspaceId: 'w1' } })
    await flushPromises()
    head(starts[0], 'main', 'origin/main')
    await flushPromises()
    await bar.get('[data-testid="git-status-fetch"]').trigger('click')
    await flushPromises()
    reply(starts[1], {
      type: 'error',
      data: {
        code,
        message: 'Autorização alterada; atualize o Git.',
        retryable: false,
        mayHaveChanged: true,
      },
    } as GitEvent['reply'])
    await flushPromises()
    expect(bar.find('[data-testid="git-sync-loading"]').exists()).toBe(false)
    expect(bar.find('[data-testid="git-sync-success"]').exists()).toBe(false)
    expect(bar.get('[role="alert"]').text()).toContain('Autorização alterada')
  })
}

for (const kind of ['fetch', 'pull', 'push'] as const) {
  for (const code of ['TIMEOUT', 'CANCELLED'] as const) {
    it(`${kind}: preserva diagnóstico ${code} e possível alteração`, async () => {
      bar = mount(GitStatusBar, { props: { workspaceId: 'w1' } })
      await flushPromises()
      head(starts[0], 'main', 'origin/main')
      await flushPromises()
      await bar.get(`[data-testid="git-status-${kind}"]`).trigger('click')
      await flushPromises()
      expect(bar.get('[aria-live="polite"]').text()).toContain('em andamento')
      reply(starts[1], {
        type: 'error',
        data: {
          code,
          message:
            code === 'TIMEOUT'
              ? 'O prazo da operação foi excedido.'
              : 'Operação cancelada.',
          retryable: false,
          mayHaveChanged: true,
        },
      } as GitEvent['reply'])
      await flushPromises()
      expect(bar.find('[data-testid="git-sync-success"]').exists()).toBe(false)
      expect(bar.find('[data-testid="git-sync-loading"]').exists()).toBe(false)
      const alert = bar.get('[role="alert"]').text()
      expect(alert).toContain('O repositório pode ter sido alterado')
      expect(alert).toContain(
        code === 'TIMEOUT'
          ? 'prazo da operação'
          : 'Pode ter ocorrido cancelamento',
      )
    })
  }
}

it('mantém falha de solicitação de cancelamento como alerta e aguarda o resultado', async () => {
  bar = mount(GitStatusBar, { props: { workspaceId: 'w1' } })
  await flushPromises()
  head(starts[0], 'main', 'origin/main')
  await flushPromises()
  await bar.get('[data-testid="git-status-push"]').trigger('click')
  await flushPromises()
  mocks.invoke.mockRejectedValueOnce({ message: 'Falha de controle.' })
  await bar.get('[data-testid="git-status-cancel"]').trigger('click')
  await flushPromises()
  expect(bar.get('[role="alert"]').text()).toContain(
    'Não foi possível solicitar cancelamento',
  )
  expect(bar.find('[data-testid="git-sync-loading"]').exists()).toBe(true)
  reply(starts[1], {
    type: 'error',
    data: {
      code: 'CANCELLED',
      message: 'Operação cancelada.',
      retryable: false,
      mayHaveChanged: true,
    },
  } as GitEvent['reply'])
  await flushPromises()
  expect(bar.get('[role="alert"]').text()).toContain('Operação cancelada.')
  expect(bar.find('[data-testid="git-sync-success"]').exists()).toBe(false)
})

it('não entrega sucesso tardio após desmontagem por perda de confiança', async () => {
  const synced = vi.fn()
  bar = mount(GitStatusBar, { props: { workspaceId: 'w1', onSynced: synced } })
  await flushPromises()
  head(starts[0], 'main', 'origin/main')
  await flushPromises()
  await bar.get('[data-testid="git-status-push"]').trigger('click')
  await flushPromises()
  bar.unmount()
  reply(starts[1], { type: 'response', data: { type: 'completed' } })
  await flushPromises()
  expect(synced).not.toHaveBeenCalled()
  expect(mocks.invoke).toHaveBeenCalledWith('operation_cancel', {
    workspaceId: 'w1',
    operationId: 'operation-2',
  })
  bar = undefined
})
