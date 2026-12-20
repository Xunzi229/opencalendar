import { copyFileSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { execFileSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'

const icons = {
  show: ['#ff696c', '#e32343', `
    <rect x="3.5" y="4.5" width="9" height="8" rx="1.5" stroke-width="1.3"/>
    <path d="M5.8 3.2V5M10.2 3.2V5M4 7H12" stroke-width="1.3"/>
    <path d="M6 9.7H6.3M9 9.7H9.3"/>`],
  hide: ['#46b6ff', '#0865df', '<path d="M4 5L8 9L12 5M4 12H12"/>'],
  settings: ['#98a7bc', '#4b586d', `
    <path stroke="none" fill="#fff" fill-rule="evenodd" d="
      M7 2.5H9L9.4 4L10 4.3L11.2 3.4L12.6 4.8L11.7 6L12 6.6L13.5 7
      V9L12 9.4L11.7 10L12.6 11.2L11.2 12.6L10 11.7L9.4 12L9 13.5
      H7L6.6 12L6 11.7L4.8 12.6L3.4 11.2L4.3 10L4 9.4L2.5 9
      V7L4 6.6L4.3 6L3.4 4.8L4.8 3.4L6 4.3L6.6 4Z
      M6 8a2 2 0 1 0 4 0a2 2 0 1 0-4 0Z"/>`],
  quit: ['#ff974c', '#eb4525', '<path d="M8 3V8M5.2 4.9a4.4 4.4 0 1 0 5.6 0"/>'],
}

const root = fileURLToPath(new URL('../', import.meta.url))
const cli = join(root, 'node_modules/@tauri-apps/cli/tauri.js')
const output = join(root, 'src-tauri/icons/menu')
mkdirSync(output, { recursive: true })
const scratch = mkdtempSync(join(tmpdir(), 'opencalendar-menu-'))
try {
  const source = join(scratch, 'icon.svg')
  for (const [name, [top, bottom, glyph]] of Object.entries(icons)) {
    writeFileSync(source, `<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16">
  <linearGradient id="tile" x2="0" y2="1">
    <stop stop-color="${top}"/><stop offset="1" stop-color="${bottom}"/>
  </linearGradient>
  <rect width="16" height="16" rx="4" fill="url(#tile)"/>
  <g fill="none" stroke="white" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">${glyph}</g>
</svg>`)
    execFileSync(process.execPath, [cli, 'icon', source, '--output', scratch, '--png', '16'], { cwd: root, stdio: 'pipe' })
    copyFileSync(join(scratch, '16x16.png'), join(output, `${name}.png`))
  }
} finally {
  rmSync(scratch, { recursive: true, force: true })
}
