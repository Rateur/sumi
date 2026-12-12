import { svelte } from '@sveltejs/vite-plugin-svelte'
import { defineConfig } from 'vite'

// Tauri expects a fixed dev port and handles its own console output. The app has two pages, the island and its
// settings window, and the site's live examples (`npm run showcase`) take both. In a browser, the settings window says
// the version it was built from.
export default defineConfig(() => ({
  plugins: [svelte()],
  clearScreen: false,
  define: { 'import.meta.env.VITE_VERSION': JSON.stringify(process.env.npm_package_version ?? 'dev') },
  build: { rollupOptions: { input: ['index.html', 'settings.html'] } },
  server: {
    port: 1420,
    strictPort: true,
    watch: { ignored: ['**/src-tauri/**'] },
  },
}))
