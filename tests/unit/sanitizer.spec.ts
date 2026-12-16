import { expect, it } from 'vitest'
import DOMPurify from 'dompurify'
it('mantém templates inertes após reparse da entrada com forms aninhados', () => {
  const clean = DOMPurify.sanitize(
    "<form><div>{</form><form>{constructor.constructor('alert(1)')()}</form>}",
    { SAFE_FOR_TEMPLATES: true },
  )
  const host = document.createElement('div')
  host.innerHTML = clean
  expect(host.textContent).not.toContain('{{')
  expect(
    DOMPurify.sanitize('<strong>seguro</strong><script>unsafe()</script>'),
  ).toBe('<strong>seguro</strong>')
})
