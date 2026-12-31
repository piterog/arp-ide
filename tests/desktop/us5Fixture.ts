import { createHash } from 'node:crypto'
import { lstat, readFile, realpath } from 'node:fs/promises'
import { resolve } from 'node:path'

export interface Us5Fixture {
  variant: 'us5-desktop-fixture-debug-v1'
  binary: string
  binarySha256: string
  root: string
  buildId: string
}

/** Harness-only selection. These values never become runtime policy overrides. */
export async function loadUs5Fixture(
  manifestPath: string,
  target: string,
): Promise<Us5Fixture> {
  const manifest = await lstat(manifestPath)
  if (!manifest.isFile() || manifest.size > 4096)
    throw new Error('Manifesto US5 inválido.')
  const value: unknown = JSON.parse(await readFile(manifestPath, 'utf8'))
  if (!value || typeof value !== 'object' || Array.isArray(value))
    throw new Error('Manifesto US5 inválido.')
  const record = value as Record<string, unknown>
  const keys = ['variant', 'binary', 'binarySha256', 'root', 'buildId']
  if (
    Object.keys(record).length !== keys.length ||
    keys.some((key) => typeof record[key] !== 'string') ||
    record.variant !== 'us5-desktop-fixture-debug-v1' ||
    !/^[a-f0-9]{64}$/.test(String(record.binarySha256)) ||
    !/^[a-f0-9]{32}$/.test(String(record.buildId))
  )
    throw new Error('Variante US5 inválida.')
  const selected = record as unknown as Us5Fixture
  const expected = resolve(target, 'us5-desktop-fixture/debug/arp-us5-fixture')
  if (
    selected.binary !== expected ||
    (await realpath(selected.binary)) !== expected ||
    !resolve(selected.root).startsWith('/') ||
    resolve(selected.root) !== selected.root ||
    selected.root === '/'
  )
    throw new Error('Caminho do build US5 inválido.')
  const binary = await lstat(expected)
  const root = await lstat(selected.root)
  if (
    !binary.isFile() ||
    binary.size > 512 * 1024 * 1024 ||
    !(binary.mode & 0o111) ||
    binary.mode & 0o022 ||
    !root.isDirectory() ||
    root.mode & 0o077 ||
    root.uid !== process.getuid?.()
  )
    throw new Error('Permissões do build US5 inválidas.')
  const bytes = await readFile(expected)
  if (
    createHash('sha256').update(bytes).digest('hex') !==
      selected.binarySha256 ||
    !bytes.includes(Buffer.from('ARP_US5_DESKTOP_FIXTURE_V1'))
  )
    throw new Error('Identidade do build US5 divergente.')
  return selected
}
