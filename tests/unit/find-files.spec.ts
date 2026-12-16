import { expect, it, vi } from 'vitest'
import { findWorkspaceFiles } from '../../src/modules/search/findFiles'
import type { SearchEvent, SearchPayload } from '../../src/shared/contracts/poc'

const invoke = vi.hoisted(() => vi.fn())
vi.mock('@tauri-apps/api/core', () => ({
  invoke,
  Channel: class {
    onmessage?: (event: SearchEvent) => void
  },
}))

const workspaceId = 'project'
const searchId = 'name-search'

it('combina lotes limitados e fecha a sessão após o resultado', async () => {
  const payloads: SearchPayload[] = [
    { type: 'fileNames', paths: ['src/Foo.php'], truncated: false },
    { type: 'fileNames', paths: ['tests/Foo.php'], truncated: true },
    {
      type: 'finished',
      status: 'succeeded',
      count: 2,
      error: null,
      diagnostic: null,
    },
  ]
  let sequence = 0
  invoke.mockReset()
  invoke.mockImplementation(async (command, args) => {
    if (command === 'workspace_find_files') return searchId
    if (command === 'search_output') {
      args.onEvent.onmessage({
        id: searchId,
        sequence,
        payload: payloads[sequence],
      })
      sequence++
      return true
    }
  })

  await expect(
    findWorkspaceFiles(workspaceId, 'foo', new AbortController().signal),
  ).resolves.toEqual({
    paths: ['src/Foo.php', 'tests/Foo.php'],
    truncated: true,
  })
  expect(invoke).toHaveBeenCalledWith('workspace_find_files', {
    workspaceId,
    query: 'foo',
  })
  expect(invoke).toHaveBeenCalledWith('search_close', { workspaceId, searchId })
})

it('fecha a sessão nativa no cancelamento mesmo com a leitura pendente', async () => {
  let reply: (sent: boolean) => void = () => {}
  const read = vi.fn(
    () =>
      new Promise<boolean>((resolve) => {
        reply = resolve
      }),
  )
  invoke.mockReset()
  invoke.mockImplementation(async (command) => {
    if (command === 'workspace_find_files') return searchId
    if (command === 'search_output') return read()
    if (command === 'search_close') reply(false)
  })

  const controller = new AbortController()
  const search = findWorkspaceFiles(workspaceId, 'foo', controller.signal)
  await vi.waitFor(() => expect(read).toHaveBeenCalledOnce())
  controller.abort()
  await expect(search).rejects.toMatchObject({ name: 'AbortError' })
  expect(
    invoke.mock.calls.filter(([command]) => command === 'search_close'),
  ).toEqual([['search_close', { workspaceId, searchId }]])
})
