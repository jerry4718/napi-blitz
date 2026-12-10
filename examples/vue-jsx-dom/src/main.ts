// Vue 3 custom renderer that targets napi-blitz's standard DOM API.
//
// The renderer comes from `@examples/vue-renderer`, so every operation
// maps to the corresponding DOM method on `HTMLElement` / `Node` rather
// than the old flat `document.*` helpers. This mirrors how a real web
// renderer would talk to the DOM.

import {
  BlitzApp,
  HTMLElement,
  HTMLDocument,
  WindowOptions,
} from '@ylcc/napi-blitz'
import { createRendererFor } from '@examples/vue-renderer'
import { App } from './App.tsx'

const BASE_HTML = `<!DOCTYPE html>
<html lang="en">
<head>
<title>Blitz DOM Demo</title>
<style>
  html, body { border: 0; margin: 0; padding: 0; }
</style>
</head>
<body></body>
</html>`

export async function bootstrap() {
  const app = BlitzApp.create()
  app.pumpLoop()

  const document = HTMLDocument.create({ baseHtml: BASE_HTML })
  const options = WindowOptions.builder()
  options.title('Blitz DOM Demo')
  await app.openWindow(document, options)

  const { createApp } = createRendererFor(document)

  const body = document.body!
  const mountEl = document.createElement('div')
  mountEl.setAttribute('id', 'app')
  body.appendChild(mountEl)

  createApp(App).mount(mountEl)

  // Print the live tree on keydown (handy for debugging the DOM).
  document.documentElement.addEventListener('keydown', () => {
    console.log(document.body?.outerHTML ?? '<no body>')
  })

  // Click anywhere outside the Vue app to spawn a random-colour block.
  // This exercises the standard DOM creation / mutation / query APIs.
  body.addEventListener('click', (ev) => {
    // Don't fire when the click lands inside the Vue app container.
    let target = ev.target as HTMLElement | null
    while (target && target !== body) {
      if (target.getAttribute('id') === 'app') return
      target = target.parentElement as HTMLElement
    }

    const hex = randomHex()
    const className = `block-${hex}`

    // Create a <style> rule for this block.
    const style = document.createElement('style')
    style.textContent = `.${className} { background-color: #${hex}; height: 40px; margin: 4px; border-radius: 6px; }`
    document.head!.appendChild(style)

    const block = document.createElement('div')
    block.setAttribute('class', className)
    block.textContent = `Block #${document.getElementsByTagName('div').length}`
    body.appendChild(block)

    // Demonstrate element-scoped queries: count blocks inside body only.
    const blocksInBody = body.getElementsByClassName('block')
    console.log(`blocks in body: ${blocksInBody.length}`)
  })
}

function randomHex(): string {
  return Math.floor(Math.random() * 0xffffff)
    .toString(16)
    .padStart(6, '0')
}
