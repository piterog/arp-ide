import vue from '@vitejs/plugin-vue'
import { defineConfig } from 'vite'
import tauri from './src-tauri/tauri.conf.json' with { type: 'json' }

export default defineConfig({
  plugins: [vue()],
  define: { 'import.meta.env.ARP_APP_VERSION': JSON.stringify(tauri.version) },
  clearScreen: false,
  server: {
    host: '127.0.0.1',
    port: 1420,
    strictPort: true,
    watch: { ignored: ['**/src-tauri/**'] },
  },
})
