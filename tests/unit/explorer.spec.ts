import { flushPromises, mount } from '@vue/test-utils'
import { expect, it, vi } from 'vitest'
import ExplorerPanel from '../../src/modules/explorer/ExplorerPanel.vue'
import type { Entry, EntryList } from '../../src/shared/contracts/workbench'

const props = { workspaceId: 'demo-workspace', activePath: null }
const rootEntries: EntryList = {
  entries: [
    { path: 'src', kind: 'directory' },
    { path: 'composer.json', kind: 'file' },
  ],
  truncated: false,
}
const srcEntries: EntryList = {
  entries: [
    { path: 'src/demo.php', kind: 'file' },
    { path: 'src/change.php', kind: 'file' },
  ],
  truncated: false,
}

it('expande sob demanda, navega por teclado e abre o arquivo selecionado', async () => {
  const list = vi.fn(async (path?: string) =>
    path === 'src' ? srcEntries : rootEntries,
  )
  const panel = mount(ExplorerPanel, {
    props: { ...props, list },
    attachTo: document.body,
  })
  try {
    await flushPromises()
    expect(list.mock.calls).toEqual([[undefined]])
    const directory = panel.get('[data-path="src"]')
    ;(directory.element as HTMLElement).focus()
    await directory.trigger('keydown', { key: 'ArrowRight' })
    await flushPromises()
    expect(list.mock.calls).toEqual([[undefined], ['src']])
    expect(directory.attributes('aria-expanded')).toBe('true')
    await directory.trigger('keydown', { key: 'ArrowRight' })
    const demo = panel.get('[data-path="src/demo.php"]')
    expect(document.activeElement).toBe(demo.element)
    await demo.trigger('keydown', { key: 'ArrowDown' })
    const change = panel.get('[data-path="src/change.php"]')
    expect(document.activeElement).toBe(change.element)
    await change.trigger('keydown', { key: 'Enter' })
    expect(panel.emitted('open')).toEqual([
      [
        {
          workspaceId: props.workspaceId,
          path: 'src/change.php',
          origin: 'explorer',
          focus: true,
        },
      ],
    ])
    await panel.setProps({ activePath: 'src/change.php' })
    expect(change.attributes('aria-current')).toBe('true')
    await change.trigger('keydown', { key: 'ArrowLeft' })
    expect(document.activeElement).toBe(directory.element)
    await directory.trigger('keydown', { key: 'ArrowLeft' })
    expect(panel.find('[data-path="src/change.php"]').exists()).toBe(false)
    await directory.trigger('keydown', { key: 'ArrowRight' })
    expect(list).toHaveBeenCalledTimes(2)
  } finally {
    panel.unmount()
  }
})

it('marca arquivos distintos para comparação e emite o par na ordem escolhida', async () => {
  const list = vi.fn(async (path?: string) =>
    path === 'src' ? srcEntries : rootEntries,
  )
  const panel = mount(ExplorerPanel, { props: { ...props, list } })
  await flushPromises()
  await panel.get('[data-path="src"]').trigger('click')
  await flushPromises()
  const first = panel.get('[data-path="src/change.php"]')
  const second = panel.get('[data-path="composer.json"]')
  await first.trigger('keydown', { key: ' ' })
  expect(panel.text()).toContain('Comparar com src/change.php')
  await first.trigger('keydown', { key: ' ' })
  expect(panel.emitted('compare')).toBeUndefined()
  await first.trigger('keydown', { key: ' ' })
  await second.trigger('keydown', { key: ' ' })
  expect(panel.emitted('compare')).toEqual([
    ['src/change.php', 'composer.json'],
  ])
  expect(panel.emitted('open')).toBeUndefined()
  panel.unmount()
})

it('distingue indisponibilidade, carregamento, limite, erro e lista vazia após atualizar', async () => {
  let finish: ((value: EntryList) => void) | undefined
  const list = vi
    .fn<(path?: string) => Promise<EntryList>>()
    .mockImplementationOnce(
      () =>
        new Promise((resolve) => {
          finish = resolve
        }),
    )
    .mockRejectedValueOnce(new Error('Pasta indisponível.'))
    .mockResolvedValueOnce({ entries: [], truncated: false })
  const panel = mount(ExplorerPanel, { props })
  expect(panel.text()).toContain('Árvore de arquivos indisponível.')
  await panel.setProps({ list })
  expect(panel.text()).toContain('Carregando…')
  const refresh = panel.get('button[aria-label="Atualizar projeto"]')
  await refresh.trigger('click')
  expect(list).toHaveBeenCalledOnce()
  finish?.({ ...rootEntries, truncated: true })
  await flushPromises()
  expect(panel.text()).toContain('Limite atingido')
  await refresh.trigger('click')
  await flushPromises()
  expect(panel.get('[role="alert"]').text()).toBe('Pasta indisponível.')
  expect(panel.find('[data-path="composer.json"]').exists()).toBe(true)
  await refresh.trigger('click')
  await flushPromises()
  expect(panel.text()).toContain('Projeto vazio.')
  expect(panel.find('[data-path="composer.json"]').exists()).toBe(false)
  panel.unmount()
})

it('descarta listagem atrasada e seleção ao trocar de workspace', async () => {
  let finish: ((value: EntryList) => void) | undefined
  const first = vi
    .fn<(path?: string) => Promise<EntryList>>()
    .mockResolvedValueOnce(rootEntries)
    .mockImplementationOnce(
      () =>
        new Promise((resolve) => {
          finish = resolve
        }),
    )
  const second = vi.fn(async () => ({ entries: [], truncated: false }))
  const panel = mount(ExplorerPanel, { props: { ...props, list: first } })
  await flushPromises()
  await panel
    .get('[data-path="composer.json"]')
    .trigger('keydown', { key: ' ' })
  await panel.get('[data-path="src"]').trigger('click')
  await panel.setProps({ workspaceId: 'other-demo', list: second })
  finish?.(srcEntries)
  await flushPromises()
  expect(panel.text()).toContain('Projeto vazio.')
  expect(panel.text()).not.toContain('composer.json')
  expect(panel.text()).not.toContain('demo.php')
  panel.unmount()
})

it('cria na pasta selecionada, atualiza só essa pasta e abre o arquivo novo', async () => {
  let entries = srcEntries
  const list = vi.fn(async (path?: string) =>
    path === 'src' ? entries : rootEntries,
  )
  const create = vi.fn(
    async (parent: string | undefined, name: string, kind: Entry['kind']) => {
      const entry = { path: `${parent}/${name}`, kind }
      entries = { entries: [...entries.entries, entry], truncated: false }
      return entry
    },
  )
  const panel = mount(ExplorerPanel, {
    props: { ...props, list, create, trusted: false },
  })
  await flushPromises()
  expect(panel.find('[aria-label="Novo arquivo"]').exists()).toBe(false)
  await panel.setProps({ trusted: true })
  await panel.get('[data-path="src"]').trigger('click')
  await flushPromises()
  await panel.get('[aria-label="Novo arquivo"]').trigger('click')
  expect(panel.get('select').element.value).toBe('src')
  expect(create).not.toHaveBeenCalled()
  await panel.get('input').setValue('Novo.php')
  await panel.get('form').trigger('submit')
  await flushPromises()
  expect(create.mock.calls).toEqual([['src', 'Novo.php', 'file']])
  expect(list.mock.calls).toEqual([[undefined], ['src'], ['src']])
  expect(panel.get('[data-path="src/Novo.php"]').text()).toBe('Novo.php')
  expect(
    panel.get('[data-path="src/Novo.php"]').attributes('aria-selected'),
  ).toBe('true')
  await panel.get('[aria-label="Novo arquivo"]').trigger('click')
  expect(panel.get('select').element.value).toBe('src')
  expect(panel.emitted('open')).toEqual([
    [
      {
        workspaceId: props.workspaceId,
        path: 'src/Novo.php',
        origin: 'explorer',
        focus: true,
      },
    ],
  ])
  panel.unmount()
})

it('escolhe a raiz, trata colisão e mantém a criação de pasta no explorador', async () => {
  const list = vi.fn(async () => rootEntries)
  const create = vi
    .fn<
      (
        parent: string | undefined,
        name: string,
        kind: Entry['kind'],
      ) => Promise<Entry>
    >()
    .mockRejectedValueOnce({
      code: 'CONFLICT',
      message: 'Já existe uma entrada com este nome.',
      retryable: false,
    })
    .mockResolvedValueOnce({ path: 'tests', kind: 'directory' })
  const panel = mount(ExplorerPanel, {
    props: { ...props, list, create, trusted: true },
  })
  await flushPromises()
  await panel.get('[aria-label="Nova pasta"]').trigger('click')
  await panel.get('select').setValue('')
  await panel.get('input').setValue('src')
  await panel.get('form').trigger('submit')
  await flushPromises()
  expect(panel.get('[role="alert"]').text()).toContain('Já existe uma entrada')
  expect(list).toHaveBeenCalledTimes(1)
  await panel.get('input').setValue('tests')
  await panel.get('form').trigger('submit')
  await flushPromises()
  expect(create.mock.calls).toEqual([
    [undefined, 'src', 'directory'],
    [undefined, 'tests', 'directory'],
  ])
  expect(panel.text()).toContain('Pasta criada: tests')
  expect(panel.emitted('open')).toBeUndefined()
  expect(list).toHaveBeenCalledTimes(2)
  panel.unmount()
})
