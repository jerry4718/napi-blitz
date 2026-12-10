// Vue 3 custom renderer targeting napi-blitz's standard DOM API.
// The renderer itself comes from `@examples/vue-renderer`.

import {
  BlitzApp,
  HTMLDocument,
  WindowOptions,
} from '@ylcc/napi-blitz'
import { createRendererFor } from '@examples/vue-renderer'
import { App } from './App.tsx'
import { WINDOW_KEY } from './useWindow.ts'

const BASE_HTML = `<!DOCTYPE html>
<html lang="en">
<head>
<title>3D Sphere Demo</title>
<style>
  html, body { border: 0; margin: 0; padding: 0; overflow: hidden; }
</style>
</head>
<body></body>
</html>`

export async function bootstrap() {
  const app = BlitzApp.create()
  app.pumpLoop()

  const document = HTMLDocument.create({ baseHtml: BASE_HTML })
  const options = WindowOptions.builder()
  options.title('3D Sphere Demo')
  const window = await app.openWindow(document, options)

  const { createApp } = createRendererFor(document)

  const body = document.body!
  const mountEl = document.createElement('div')
  mountEl.setAttribute('id', 'app')
  body.appendChild(mountEl)

  const vueApp = createApp(App)

  vueApp.provide(WINDOW_KEY, window)

  vueApp.mount(mountEl)

  window.addEventListener("close", () => vueApp.unmount())
}
