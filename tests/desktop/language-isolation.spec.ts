import { chooseMenu } from './menu'
import { browser } from '@wdio/globals'
import assert from 'node:assert/strict'
import { readFile } from 'node:fs/promises'
import { join } from 'node:path'

const paths = [
  process.env.ARP_WINDOW_SESSION_1,
  process.env.ARP_WINDOW_SESSION_2,
]
const nativeTest = paths.every(Boolean) ? it : it.skip

nativeTest(
  'vincula notificações e comandos LSP à janela proprietária',
  async function () {
    this.timeout(300000)
    const sessions = await Promise.all(
      paths.map(async (path) => {
        assert.ok(path)
        const session = JSON.parse(await readFile(path, 'utf8')) as {
          base: string
          repo: string
          marker: string
        }
        assert.ok(session.base.startsWith('/tmp/arp-poc-validation-'))
        assert.equal(session.repo, join(session.base, 'repo'))
        const source = await readFile(
          join(session.repo, 'src/demo.php'),
          'utf8',
        )
        assert.ok(source.includes(session.marker))
        return { ...session, source }
      }),
    )
    assert.notEqual(sessions[0]!.repo, sessions[1]!.repo)
    const first = (await browser.getWindowHandles())[0]!
    await chooseMenu('Arquivo', 'window.new')
    await browser.waitUntil(
      async () => (await browser.getWindowHandles()).length === 2,
    )
    const second = (await browser.getWindowHandles()).find(
      (handle) => handle !== first,
    )!
    const ids: string[] = []

    for (const [index, handle] of [first, second].entries()) {
      await browser.switchToWindow(handle)
      console.log(`Janela ${index + 1}: selecione ${sessions[index]!.repo}`)
      const id = await browser.execute(async () => {
        const bridge = (
          window as unknown as {
            __TAURI_INTERNALS__: {
              invoke: (
                command: string,
                args: unknown,
              ) => Promise<{ id: string }>
            }
          }
        ).__TAURI_INTERNALS__
        const ws = await bridge.invoke('workspace_open', {})
        await bridge.invoke('workspace_set_target', {
          workspaceId: ws.id,
          generation: 0,
          target: { phpTarget: '7.0', laravelMajor: null },
        })
        return ws.id
      })
      assert.ok(id)
      ids.push(id)
      await browser.execute(async (workspaceId) => {
        const host = window as unknown as {
          __TAURI_INTERNALS__: {
            invoke: (command: string, args: unknown) => Promise<unknown>
            transformCallback: (
              handler: (frame: { message?: { workspaceId: string } }) => void,
            ) => number
          }
          arpFrames: string[]
        }
        const bridge = host.__TAURI_INTERNALS__
        host.arpFrames = []
        await bridge.invoke('workspace_set_trust', {
          id: workspaceId,
          trust: 'trusted',
        })
        const callbackId = bridge.transformCallback((frame) => {
          if (frame.message) host.arpFrames.push(frame.message.workspaceId)
        })
        await bridge.invoke('language_start', {
          workspaceId,
          onNotification: `__CHANNEL__:${callbackId}`,
        })
      }, id)
      await browser.execute(
        async (workspaceId, text) => {
          const bridge = (
            window as unknown as {
              __TAURI_INTERNALS__: {
                invoke: (command: string, args: unknown) => Promise<unknown>
              }
            }
          ).__TAURI_INTERNALS__
          await bridge.invoke('language_change', {
            workspaceId,
            method: 'textDocument/didOpen',
            params: {
              textDocument: {
                uri: `arp://${workspaceId}/src/demo.php`,
                languageId: 'php',
                version: 1,
                text,
              },
            },
          })
        },
        id,
        sessions[index]!.source,
      )
      await browser.waitUntil(
        async () =>
          (await browser.execute(
            () =>
              (window as unknown as { arpFrames: string[] }).arpFrames.length,
          )) > 0,
        { timeout: 60000 },
      )
    }
    assert.notEqual(ids[0], ids[1])
    await browser.switchToWindow(second)
    const unauthorized = await browser.execute(async (workspaceId) => {
      const bridge = (
        window as unknown as {
          __TAURI_INTERNALS__: {
            invoke: (command: string, args: unknown) => Promise<unknown>
            transformCallback: (handler: () => void) => number
          }
        }
      ).__TAURI_INTERNALS__
      const callbackId = bridge.transformCallback(() => {})
      try {
        await bridge.invoke('language_start', {
          workspaceId,
          onNotification: `__CHANNEL__:${callbackId}`,
        })
        return 'accepted'
      } catch (error) {
        return (error as { code?: string }).code ?? String(error)
      }
    }, ids[0]!)
    assert.equal(unauthorized, 'UNAUTHORIZED')
    for (const [index, handle] of [first, second].entries()) {
      await browser.switchToWindow(handle)
      const frames = await browser.execute(
        () => (window as unknown as { arpFrames: string[] }).arpFrames,
      )
      assert.ok(frames.length > 0)
      assert.ok(
        frames.every((id) => id === ids[index]),
        'canal recebeu notificação de outro workspace',
      )
      await browser.execute(async (id) => {
        const bridge = (
          window as unknown as {
            __TAURI_INTERNALS__: {
              invoke: (command: string, args: unknown) => Promise<unknown>
            }
          }
        ).__TAURI_INTERNALS__
        await bridge.invoke('workspace_close', { id })
      }, ids[index]!)
    }
  },
)
