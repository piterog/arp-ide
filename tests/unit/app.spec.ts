import { mount } from '@vue/test-utils'
import { expect, it } from 'vitest'
import App from '../../src/App.vue'

it('renderiza a janela inicial da PoC', () => {
  const app = mount(App)
  expect(app.get('main h1').text()).toBe('ArP — Artisan PHP')
})
