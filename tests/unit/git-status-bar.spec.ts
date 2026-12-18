import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, expect, it, vi } from 'vitest'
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
  expect(bar.text()).toContain('Push em andamento…')
  await bar.get('[data-testid="git-status-cancel"]').trigger('click')
  expect(mocks.invoke).toHaveBeenCalledWith('operation_cancel', {
    workspaceId: 'w1',
    operationId: 'operation-2',
  })
  reply(starts[1], { type: 'response', data: { type: 'completed' } })
  await flushPromises()
  expect(bar.get('[role="status"]').text()).toBe('Push concluído.')
  expect(bar.emitted('synced')).toHaveLength(1)
  expect(starts[2].request).toEqual({ type: 'head' })

  await bar.get('[data-testid="git-status-branch"]').trigger('click')
  expect(bar.emitted('branches')).toHaveLength(1)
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
