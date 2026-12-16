import { mount } from '@vue/test-utils'
import { defineComponent, h, nextTick, onUnmounted, ref } from 'vue'
import { expect, it, vi } from 'vitest'
import WorkbenchLayout from '../../src/layouts/WorkbenchLayout.vue'

it('monta a ferramenta no primeiro uso, conserva seu estado e desmonta ao fechar o projeto', async () => {
  const disposed = vi.fn()
  const panel = defineComponent({
    setup() {
      const count = ref(0)
      onUnmounted(disposed)
      return () =>
        h('button', { onClick: () => count.value++ }, `Sessões: ${count.value}`)
    },
  })

  const app = mount(WorkbenchLayout, {
    attachTo: document.body,
    props: { panel: null, workspaceOpen: false },
    slots: {
      welcome: '<h1>ArP — Artisan PHP</h1>',
      project: '<div>Projeto de demonstração</div>',
      editor: '<div>Editor PHP</div>',
      terminal: () => h(panel),
      status: '<div>UTF-8</div>',
    },
  })
  expect(app.get('main h1').text()).toBe('ArP — Artisan PHP')
  expect(app.find('[data-tool="terminal"]').exists()).toBe(false)
  expect(app.get('footer').text()).toBe('UTF-8')

  await app.setProps({ workspaceOpen: true })
  const toggle = app.get('[data-tool="terminal"]')
  expect(app.get('aside').text()).toContain('Projeto de demonstração')
  expect(app.get('main').text()).toBe('Editor PHP')
  expect(app.find('[data-panel="terminal"] .pane-content').exists()).toBe(false)

  await toggle.trigger('click')
  expect(app.emitted('update:panel')).toEqual([['terminal']])
  await app.setProps({ panel: 'terminal' })
  app.vm.focusPanel('terminal')
  const terminal = app.get('[data-panel="terminal"]')
  expect(document.activeElement).toBe(terminal.element)
  const sessions = terminal.get('.pane-content button')
  await sessions.trigger('click')
  expect(sessions.text()).toBe('Sessões: 1')

  terminal.get<HTMLButtonElement>('.pane-close').element.focus()
  await terminal.get('.pane-close').trigger('click')
  expect(app.emitted('update:panel')).toEqual([['terminal'], [null]])
  await app.setProps({ panel: null })
  await nextTick()
  expect(document.activeElement).toBe(toggle.element)
  expect(terminal.isVisible()).toBe(false)
  expect(disposed).not.toHaveBeenCalled()

  await app.setProps({ panel: 'terminal' })
  expect(terminal.isVisible()).toBe(true)
  expect(sessions.text()).toBe('Sessões: 1')

  await app.setProps({ workspaceOpen: false, panel: null })
  expect(disposed).toHaveBeenCalledTimes(1)
  await app.setProps({ workspaceOpen: true, panel: 'terminal' })
  expect(app.get('[data-panel="terminal"] .pane-content button').text()).toBe(
    'Sessões: 0',
  )
  app.unmount()
})

it('redimensiona o projeto e o painel inferior pelo teclado dentro dos limites', async () => {
  const app = mount(WorkbenchLayout, {
    props: { panel: 'search', workspaceOpen: true },
  })
  const project = app.get('.splitter-project')
  const bottom = app.get('.splitter-bottom')

  expect(project.attributes('aria-valuenow')).toBe('248')
  await project.trigger('keydown', { key: 'ArrowRight' })
  expect(project.attributes('aria-valuenow')).toBe('260')
  await project.trigger('keydown', { key: 'Home' })
  await project.trigger('keydown', { key: 'ArrowLeft' })
  expect(project.attributes('aria-valuenow')).toBe('144')

  await bottom.trigger('keydown', { key: 'ArrowUp', shiftKey: true })
  expect(bottom.attributes('aria-valuenow')).toBe('292')
  await bottom.trigger('keydown', { key: 'End' })
  await bottom.trigger('keydown', { key: 'ArrowUp' })
  expect(bottom.attributes('aria-valuenow')).toBe('500')
  app.unmount()
})

it('recupera dimensões limitadas e volta aos padrões ao trocar de projeto', async () => {
  const app = mount(WorkbenchLayout, {
    props: { panel: 'ai', workspaceOpen: true },
  })
  app.vm.restoreLayout({ project: -1, bottom: Number.NaN, right: 1000 })
  expect(app.vm.getLayout()).toEqual({ project: 144, bottom: 260, right: 500 })
  const layout = app.vm.getLayout()
  layout.project = 200
  expect(app.vm.getLayout().project).toBe(144)
  await app.setProps({ workspaceOpen: false, panel: null })
  expect(app.vm.getLayout()).toEqual({ project: 248, bottom: 260, right: 320 })
  app.unmount()
})
