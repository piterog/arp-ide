import { flushPromises, mount } from '@vue/test-utils'
import { expect, it } from 'vitest'
import ExplorerPanel from '../../src/modules/explorer/ExplorerPanel.vue'
import {
  fileIcon,
  iconNames,
  iconUrl,
} from '../../src/modules/explorer/fileIcons'

it('associa cada tipo a um ícone copiado e cai no padrão', () => {
  for (const icon of [...iconNames, 'file', 'folder', 'folder-open'])
    expect(iconUrl(icon), icon).toBeTruthy()
  const icon = (path: string) =>
    [...iconNames, 'file'].find(
      (name) => iconUrl(name) === fileIcon(path, 'file'),
    )
  expect(icon('resources/views/home.blade.php')).toBe('laravel')
  expect(icon('app/Models/User.php')).toBe('php')
  expect(icon('composer.json')).toBe('json')
  expect(icon('package.json')).toBe('nodejs')
  expect(icon('.env')).toBe('tune')
  expect(icon('.env.example')).toBe('tune')
  expect(icon('Dockerfile')).toBe('docker')
  expect(icon('.eslintrc.json')).toBe('json')
  expect(icon('Makefile')).toBe('file')
  expect(icon('notes.unknown')).toBe('file')
  expect(fileIcon('src', 'directory', true)).toBe(iconUrl('folder-open'))
  expect(fileIcon('src', 'directory')).toBe(iconUrl('folder'))
})

it('esmaece entradas ignoradas e anuncia o estado ao leitor de tela', async () => {
  const panel = mount(ExplorerPanel, {
    props: {
      workspaceId: 'demo-workspace',
      activePath: null,
      list: async () => ({
        entries: [
          { path: 'vendor', kind: 'directory', ignored: true },
          { path: 'app.php', kind: 'file', ignored: false },
        ],
        truncated: false,
      }),
    },
  })
  await flushPromises()
  const vendor = panel.get('[data-path="vendor"]')
  expect(vendor.classes()).toContain('ignored')
  expect(vendor.text()).toBe('vendor, ignorado')
  expect(vendor.get('img').attributes('alt')).toBe('')
  const app = panel.get('[data-path="app.php"]')
  expect(app.classes()).not.toContain('ignored')
  expect(app.text()).toBe('app.php')
  expect(app.get('img').attributes('src')).toBe(iconUrl('php'))
})
