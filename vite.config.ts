import react from '@vitejs/plugin-react'
import { defineConfig } from 'vite'
import { appleCalendars } from './src/renderer/src/subscriptions'

export default defineConfig({
  plugins: [react()],
  root: 'src/renderer',
  base: './',
  server: {
    // Apple 的订阅源未开放跨域，开发预览只转发预设的五个路径。
    proxy: Object.fromEntries(appleCalendars.map(({ url }) => {
      const { origin, pathname } = new URL(url)
      return [`^${pathname.replace('.', '\\.')}$`, { target: origin, changeOrigin: true }]
    })),
  },
  build: {
    outDir: '../../dist/renderer',
    emptyOutDir: true,
  },
})
