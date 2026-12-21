import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'
import tailwind from '@tailwindcss/vite'
export default defineConfig({
  plugins: [react(), tailwind()],
  clearScreen: false,
  server: { host: '0.0.0.0', port: 1420, strictPort: true, hmr: process.env.TAURI_DEV_HOST ? { host: process.env.TAURI_DEV_HOST, port: 1421 } : undefined },
  envPrefix: ['VITE_', 'TAURI_ENV_*'],
})
