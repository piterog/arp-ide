import { browser } from '@wdio/globals'
import type { AiEvent } from '../../src/shared/contracts/poc'

interface TestHost {
  __TAURI_INTERNALS__: {
    invoke: (command: string, args: unknown) => Promise<unknown>
    transformCallback: (
      callback: (frame: { message?: AiEvent }) => void,
    ) => number
  }
  us5Frames?: Record<string, AiEvent>
}

/** Test-side use of the actual typed IPC handler; no application fixture endpoint. */
export async function invokeForTest<T>(
  command: string,
  args: unknown,
): Promise<T> {
  return browser.execute(
    async (name, parameters) => {
      return (window as unknown as TestHost).__TAURI_INTERNALS__.invoke(
        name,
        parameters,
      )
    },
    command,
    args,
  ) as Promise<T>
}

export async function startAi(workspaceId: string, request: unknown) {
  const key = `${Date.now()}-${Math.random()}`
  const operation = (await browser.execute(
    async (id, parameters, eventKey) => {
      const host = window as unknown as TestHost
      host.us5Frames ??= {}
      const callback = host.__TAURI_INTERNALS__.transformCallback((frame) => {
        if (frame.message) host.us5Frames![eventKey] = frame.message
      })
      return host.__TAURI_INTERNALS__.invoke('ai_start', {
        workspaceId: id,
        request: parameters,
        onResult: `__CHANNEL__:${callback}`,
      })
    },
    workspaceId,
    request,
    key,
  )) as { id: string }
  return { key, operationId: operation.id }
}

export async function finishAi(started: { key: string; operationId: string }) {
  await browser.waitUntil(
    async () =>
      Boolean(
        await browser.execute(
          (key) => (window as unknown as TestHost).us5Frames?.[key],
          started.key,
        ),
      ),
    { timeout: 30000 },
  )
  const event = await browser.execute((key) => {
    const host = window as unknown as TestHost
    const result = host.us5Frames![key]!
    delete host.us5Frames![key]
    return result
  }, started.key)
  if (event.operationId !== started.operationId)
    throw new Error('wrong operation delivery')
  return event.reply
}

export async function requestAi(workspaceId: string, request: unknown) {
  return finishAi(await startAi(workspaceId, request))
}
