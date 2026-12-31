import { spawn, type ChildProcess } from 'node:child_process'
import { once } from 'node:events'
import { constants } from 'node:fs'
import { access, mkdtemp, rm } from 'node:fs/promises'
import { createServer } from 'node:net'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { setTimeout } from 'node:timers/promises'
import { fileURLToPath } from 'node:url'
import { execFile } from 'node:child_process'
import { promisify } from 'node:util'
import { mkdir } from 'node:fs/promises'
import { loadUs5Fixture } from './us5Fixture'

const hostname = '127.0.0.1'
const port = 4444
const nativePort = 4445
const target = new URL('../../src-tauri/target/', import.meta.url)
const fixture = process.env.ARP_US5_DESKTOP_MANIFEST
  ? await loadUs5Fixture(
      process.env.ARP_US5_DESKTOP_MANIFEST,
      fileURLToPath(target),
    )
  : undefined
const application =
  fixture?.binary ?? fileURLToPath(new URL('release/arp-poc', target))
const driverPath = fileURLToPath(new URL('poc-tools/bin/tauri-driver', target))
const startupDemo = process.env.ARP_STARTUP_DEMO
if (
  startupDemo &&
  !/^\/tmp\/arp-poc-validation-[\w-]+\/repo$/.test(startupDemo)
)
  throw new Error(
    'Use um repositório de demonstração para o teste de abertura.',
  )
const tauriCapabilities = {
  'tauri:options': {
    application,
    ...(startupDemo ? { args: ['.'] } : {}),
  },
  'wdio:enforceWebDriverClassic': true,
}
let driver: ChildProcess | undefined
let profile: string | undefined

async function checkPort(candidate: number) {
  const server = createServer()
  server.listen(candidate, hostname)
  try {
    await once(server, 'listening')
  } catch (cause) {
    throw new Error(
      `Porta do WebDriver indisponível em ${hostname}:${candidate}`,
      { cause },
    )
  }
  const closed = once(server, 'close')
  server.close()
  await closed
}

function signalDriver() {
  driver?.kill()
}

async function stopDriver() {
  try {
    if (driver && driver.exitCode === null && driver.signalCode === null) {
      const exited = once(driver, 'exit', { signal: AbortSignal.timeout(3000) })
      signalDriver()
      await exited
    }
  } catch (error) {
    driver?.kill('SIGKILL')
    throw error
  } finally {
    process.off('exit', signalDriver)
    driver = undefined
    if (profile) {
      await rm(profile, { recursive: true, force: true })
      profile = undefined
    }
  }
}

export const config = {
  runner: 'local',
  hostname,
  port,
  path: '/',
  specs: ['./*.spec.ts'],
  maxInstances: 1,
  capabilities: [tauriCapabilities],
  logLevel: 'warn',
  framework: 'mocha',
  injectGlobals: false,
  reporters: ['spec'],
  mochaOpts: { timeout: 15000 },
  waitforTimeout: 5000,
  connectionRetryCount: 0,
  connectionRetryTimeout: 15000,

  async onPrepare() {
    await access(application, constants.X_OK).catch((cause: unknown) => {
      throw new Error('Compile a PoC com npm run tauri -- build --no-bundle.', {
        cause,
      })
    })
    await access(driverPath, constants.X_OK).catch((cause: unknown) => {
      throw new Error('Instale o tauri-driver local conforme o guia da PoC.', {
        cause,
      })
    })
    await Promise.all([checkPort(port), checkPort(nativePort)])
    if (fixture) {
      const { stdout } = await promisify(execFile)(application, [
        '--internal-us5-fixture-info',
      ])
      const info = JSON.parse(stdout) as {
        marker: string
        root: string
        buildId: string
      }
      if (
        info.marker !== 'ARP_US5_DESKTOP_FIXTURE_V1' ||
        info.root !== fixture.root ||
        info.buildId !== fixture.buildId
      )
        throw new Error('Manifesto e variante US5 não correspondem.')
      profile = join(fixture.root, 'profile')
      for (const folder of ['home', 'cache', 'config', 'data', 'state'])
        await mkdir(join(profile, folder), { mode: 0o700, recursive: true })
    } else {
      profile = await mkdtemp(join(tmpdir(), 'arp-poc-webdriver-'))
    }
    try {
      driver = spawn(
        driverPath,
        [
          '--port',
          String(port),
          '--native-port',
          String(nativePort),
          '--native-host',
          hostname,
        ],
        {
          cwd: startupDemo,
          stdio: 'inherit',
          env: {
            ...Object.fromEntries(
              Object.entries(process.env).filter(
                ([name]) =>
                  !fixture ||
                  ![
                    'ARP_US5_DESKTOP_MANIFEST',
                    'ARP_TEST_PRIVATE_FS',
                    'ARP_TEST_SUPERVISOR',
                  ].includes(name),
              ),
            ),
            ...(fixture ? { HOME: join(profile, 'home') } : {}),
            XDG_CACHE_HOME: join(profile, 'cache'),
            XDG_CONFIG_HOME: join(profile, 'config'),
            XDG_DATA_HOME: join(profile, 'data'),
            XDG_STATE_HOME: join(profile, 'state'),
          },
        },
      )
      await once(driver, 'spawn')
      process.once('exit', signalDriver)

      const deadline = Date.now() + 5000
      while (
        Date.now() < deadline &&
        driver.exitCode === null &&
        driver.signalCode === null
      ) {
        const response = await fetch(`http://${hostname}:${port}/status`, {
          signal: AbortSignal.timeout(300),
        }).catch(() => undefined)
        if (response?.ok) return
        await setTimeout(100)
      }
      throw new Error(
        'tauri-driver/WebKitWebDriver não iniciou no prazo de 5 s.',
      )
    } catch (error) {
      await stopDriver()
      throw error
    }
  },

  onComplete: stopDriver,
} satisfies WebdriverIO.Config
