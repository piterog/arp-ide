import { enableAutoUnmount, mount } from '@vue/test-utils'
import { afterEach, expect, it, vi } from 'vitest'
import WorkbenchMenu from '../../src/layouts/WorkbenchMenu.vue'
import { createCommandRegistry } from '../../src/shared/commands/registry'

enableAutoUnmount(afterEach)

it('navega pelos menus, explica itens indisponíveis e devolve o foco', async () => {
  const open = vi.fn()
  const registry = createCommandRegistry({
    'project.open': { run: open },
    'files.quickOpen': {
      run: vi.fn(),
      unavailable: () => 'Abra um projeto.',
    },
  })
  const host = document.createElement('div')
  document.body.append(host)
  const menu = mount(WorkbenchMenu, { props: { registry }, attachTo: host })
  const file = menu.get('[aria-label="Arquivo"]')
  const trigger = file.element as HTMLElement
  trigger.focus()
  await file.trigger('keydown', { key: 'ArrowDown' })

  const first = menu.get('[data-command="project.open"]')
  expect(document.activeElement).toBe(first.element)
  await first.trigger('keydown', { key: 'ArrowDown' })
  const disabled = menu.get('[data-command="files.quickOpen"]')
  expect(document.activeElement).toBe(disabled.element)
  expect(disabled.attributes('aria-disabled')).toBe('true')
  expect(disabled.text()).toContain('Abra um projeto.')
  await disabled.trigger('click')
  expect(menu.find('[role="menu"]').exists()).toBe(true)

  await disabled.trigger('keydown', { key: 'Escape' })
  expect(menu.find('[role="menu"]').exists()).toBe(false)
  expect(document.activeElement).toBe(file.element)
  await file.trigger('keydown', { key: 'ArrowRight' })
  expect(document.activeElement).toBe(menu.get('[aria-label="Editar"]').element)
  await file.trigger('click')
  await first.trigger('click')
  expect(open).toHaveBeenCalledOnce()
  expect(menu.find('[role="menu"]').exists()).toBe(false)
  host.remove()
})
