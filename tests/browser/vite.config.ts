import { readFileSync } from 'node:fs'
import { defineConfig, mergeConfig } from 'vite'
import base from '../../vite.config.ts'

const nativeConfig = JSON.parse(
  readFileSync(
    new URL('../../src-tauri/tauri.conf.json', import.meta.url),
    'utf8',
  ),
) as {
  app: { security: { csp: string } }
}

export default mergeConfig(
  base,
  defineConfig({
    build: {
      outDir: 'src-tauri/target/browser-fixture',
      emptyOutDir: true,
      rollupOptions: { input: 'tests/browser/editor.html' },
    },
    plugins: [
      {
        name: 'isolated-editor-style-policy-comparison',
        configurePreviewServer(server) {
          server.middlewares.use((request, response, next) => {
            const url = new URL(request.url ?? '/', 'http://127.0.0.1')
            if (url.pathname === '/tests/browser/editor.html') {
              const candidate = url.searchParams.get('styles') === 'candidate'
              // Only the ordinary test browser uses this response policy. No native config is changed.
              const policy = nativeConfig.app.security.csp
                .replace(
                  /style-src[^;]*/,
                  candidate
                    ? "style-src 'self' 'unsafe-inline'"
                    : "style-src 'self'",
                )
                .replace(/connect-src[^;]*/, "connect-src 'self'")
              response.setHeader('Content-Security-Policy', policy)
            }
            next()
          })
        },
      },
    ],
  }),
)
