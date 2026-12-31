import { afterEach, describe, expect, it } from 'vitest'
import { mkdtemp, mkdir, rm, writeFile, chmod } from 'node:fs/promises'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { createHash } from 'node:crypto'
import { loadUs5Fixture } from '../desktop/us5Fixture'

const roots: string[] = []
afterEach(async () => {
  await Promise.all(
    roots.splice(0).map((root) => rm(root, { recursive: true })),
  )
})
async function fixture() {
  const root = await mkdtemp(join(tmpdir(), 'arp-us5-manifest-test-'))
  roots.push(root)
  const target = join(root, 'target')
  const binary = join(target, 'us5-desktop-fixture/debug/arp-us5-fixture')
  await mkdir(join(target, 'us5-desktop-fixture/debug'), { recursive: true })
  const bytes = Buffer.from('ARP_US5_DESKTOP_FIXTURE_V1\nsynthetic test binary')
  await writeFile(binary, bytes)
  await chmod(binary, 0o700)
  const manifest = join(root, 'manifest.json')
  const data = {
    variant: 'us5-desktop-fixture-debug-v1',
    binary,
    binarySha256: createHash('sha256').update(bytes).digest('hex'),
    root: join(root, 'private'),
    buildId: '1234567890abcdef1234567890abcdef',
  }
  await mkdir(data.root, { mode: 0o700 })
  await writeFile(manifest, JSON.stringify(data))
  return { manifest, data, target, binary }
}

describe('US5 dedicated desktop build selection', () => {
  it('selects only the exact dedicated executable with matching hash/marker', async () => {
    const f = await fixture()
    expect((await loadUs5Fixture(f.manifest, f.target)).binary).toBe(f.binary)
  })
  it('refuses a modified executable instead of falling back', async () => {
    const f = await fixture()
    await writeFile(f.binary, 'replacement')
    await expect(loadUs5Fixture(f.manifest, f.target)).rejects.toThrow()
  })
  it('refuses the normal release path even with a matching manifest', async () => {
    const f = await fixture()
    f.data.binary = join(f.target, 'release/arp-poc')
    await writeFile(f.manifest, JSON.stringify(f.data))
    await expect(loadUs5Fixture(f.manifest, f.target)).rejects.toThrow()
  })
  it('refuses wrong variants and unexpected fields', async () => {
    const f = await fixture()
    await writeFile(
      f.manifest,
      JSON.stringify({ ...f.data, variant: 'release' }),
    )
    await expect(loadUs5Fixture(f.manifest, f.target)).rejects.toThrow()
    await writeFile(
      f.manifest,
      JSON.stringify({ ...f.data, program: '/bin/sh' }),
    )
    await expect(loadUs5Fixture(f.manifest, f.target)).rejects.toThrow()
  })
})
