import { spawn, type ChildProcess } from 'node:child_process'
import { once } from 'node:events'
import { mkdtemp, rm } from 'node:fs/promises'
import { createServer } from 'node:net'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { setTimeout as delay } from 'node:timers/promises'

const hostname = '127.0.0.1'
const port = 4446
const vitePort = 1421
const layoutComparison = process.env.ARP_BROWSER_LAYOUT === '1'
const children: ChildProcess[] = []
let profile: string | undefined
const webkitCapabilities = {
  'webkitgtk:browserOptions': {
    binary: '/usr/libexec/webkit2gtk-4.1/MiniBrowser',
    args: ['--automation'],
  },
  'wdio:enforceWebDriverClassic': true,
}

async function checkPort(candidate: number) {
  const server = createServer().listen(candidate, hostname)
  await once(server, 'listening')
  const closed = once(server, 'close')
  server.close()
  await closed
}

async function stop() {
  const outcomes = await Promise.allSettled(
    children.splice(0).map(async (child) => {
      if (child.exitCode !== null || child.signalCode !== null) return
      const exited = once(child, 'exit', { signal: AbortSignal.timeout(3000) })
      child.kill('SIGTERM')
      try {
        await exited
      } catch {
        const forced = once(child, 'exit', {
          signal: AbortSignal.timeout(2000),
        })
        child.kill('SIGKILL')
        await forced
      }
    }),
  )
  if (profile) {
    await rm(profile, { recursive: true, force: true })
    profile = undefined
  }
  const failures = outcomes.filter((result) => result.status === 'rejected')
  if (failures.length)
    throw new AggregateError(
      failures.map((result) => result.reason),
      'Falha ao coletar drivers de teclado',
    )
}

export const config = {
  runner: 'local',
  hostname,
  port,
  path: '/',
  baseUrl: `http://${hostname}:${vitePort}`,
  specs: [
    layoutComparison ? './editor-layout.spec.ts' : './editor-shortcuts.spec.ts',
  ],
  maxInstances: 1,
  capabilities: [webkitCapabilities],
  logLevel: 'warn',
  framework: 'mocha',
  injectGlobals: false,
  reporters: ['spec'],
  mochaOpts: { timeout: 30000 },
  waitforTimeout: 10000,
  connectionRetryCount: 0,
  connectionRetryTimeout: 15000,
  async onPrepare() {
    await Promise.all([checkPort(port), checkPort(vitePort)])
    profile = await mkdtemp(join(tmpdir(), 'arp-keyboard-webkit-'))
    const env = {
      ...process.env,
      XDG_DATA_HOME: join(profile, 'data'),
      XDG_CONFIG_HOME: join(profile, 'config'),
      XDG_CACHE_HOME: join(profile, 'cache'),
    }
    try {
      for (const [executable, args] of [
        ['WebKitWebDriver', ['--host=127.0.0.1', `--port=${port}`]],
        [
          process.execPath,
          [
            'node_modules/vite/bin/vite.js',
            ...(layoutComparison
              ? ['preview', '--config', 'tests/browser/vite.config.ts']
              : []),
            '--host',
            hostname,
            '--port',
            String(vitePort),
            '--strictPort',
          ],
        ],
      ] as const) {
        const child = spawn(executable, [...args], {
          env,
          stdio: 'inherit',
        })
        children.push(child)
        await once(child, 'spawn')
      }
      for (const endpoint of [
        `http://${hostname}:${port}/status`,
        `http://${hostname}:${vitePort}/tests/browser/editor.html`,
      ]) {
        const deadline = Date.now() + 10000
        let ready = false
        while (Date.now() < deadline) {
          const response = await fetch(endpoint, {
            signal: AbortSignal.timeout(500),
          }).catch(() => undefined)
          if (response?.ok) {
            ready = true
            break
          }
          await delay(100)
        }
        if (!ready) throw new Error(`Driver/fixture não iniciou: ${endpoint}`)
      }
    } catch (error) {
      await stop()
      throw error
    }
  },
  onComplete: stop,
} satisfies WebdriverIO.Config
