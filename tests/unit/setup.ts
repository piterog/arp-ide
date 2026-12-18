// jsdom has no modal <dialog> API.
globalThis.HTMLDialogElement.prototype.showModal ??= function (
  this: HTMLDialogElement,
) {
  this.setAttribute('open', '')
}
globalThis.HTMLDialogElement.prototype.close ??= function (
  this: HTMLDialogElement,
) {
  if (!this.hasAttribute('open')) return
  this.removeAttribute('open')
  this.dispatchEvent(new globalThis.Event('close'))
}
