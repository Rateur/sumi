import { svelte } from '@sveltejs/vite-plugin-svelte'
import { defineConfig } from 'vite'

// Tauri expects a fixed dev port and handles its own console output. The app has two pages, the island and its
// settings window; the site's live examples (`npm run showcase`) take the island alone.
export default defineConfig(({ mode }) => ({
  plugins: [svelte()],
  clearScreen: false,
  build: mode === 'showcase' ? {} : { rollupOptions: { input: ['index.html', 'settings.html'] } },
  server: {
    port: 1420,
    strictPort: true,
    watch: { ignored: ['**/src-tauri/**'] },
  },
}))
