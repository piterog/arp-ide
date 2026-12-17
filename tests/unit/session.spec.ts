import { invoke } from '@tauri-apps/api/core'
import { expect, it, vi } from 'vitest'
import {
  privateSession,
  sessionMetadata,
} from '../../src/modules/workspace/session'

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }))
const call = vi.mocked(invoke)
const dimensions = { project: 248, right: 320, bottom: 260 }

it('preserva a aba ativa no limite e exclui texto e confiança dos metadados', () => {
  const paths = Array.from({ length: 35 }, (_, n) => n + '.php')
  const layout = sessionMetadata(paths, '34.php', dimensions, () => ({
    line: 5,
    column: 2,
  }))
  expect(layout.tabs).toHaveLength(32)
  expect(layout.tabs.at(-1)).toEqual({ path: '34.php', line: 5, column: 2 })
  expect(Object.keys(layout).sort()).toEqual([
    'active',
    'dimensions',
    'tabs',
    'version',
  ])
})

it('esquecer cancela gravações agendadas e espera a operação em curso', async () => {
  call.mockReset().mockResolvedValue(null)
  const state = privateSession('demo', () =>
    sessionMetadata(['a.php'], 'a.php', dimensions, () => undefined),
  )
  await state.load()
  let finish!: () => void
  call.mockImplementationOnce(
    () =>
      new Promise<void>((resolve) => {
        finish = resolve
      }),
  )
  const saving = state.flush()
  await Promise.resolve()
  state.schedule()
  const forgetting = state.forget()
  expect(call).not.toHaveBeenCalledWith(
    'workspace_session_forget',
    expect.anything(),
  )
  finish()
  await Promise.all([saving, forgetting])
  await state.flush()
  expect(call).toHaveBeenLastCalledWith('workspace_session_forget', {
    workspaceId: 'demo',
  })
  expect(state.forgotten.value).toBe(true)
})

it('uma leitura inválida impede substituir a sessão anterior silenciosamente', async () => {
  call
    .mockReset()
    .mockRejectedValueOnce(new Error('inválida'))
    .mockResolvedValue(null)
  const state = privateSession('demo', () =>
    sessionMetadata([], null, dimensions, () => undefined),
  )
  await state.load()
  await state.flush()
  expect(state.sessionError.value).toContain('preservado')
  expect(call).not.toHaveBeenCalledWith(
    'workspace_session_write',
    expect.anything(),
  )
})

it.each([120, 500, 950, 16384])(
  'guarda a altura desejada %i no formato v1',
  (bottom) => {
    const snapshot = sessionMetadata(
      [],
      null,
      { ...dimensions, bottom },
      () => undefined,
    )
    expect(snapshot.version).toBe(1)
    expect(snapshot.dimensions.bottom).toBe(bottom)
  },
)
