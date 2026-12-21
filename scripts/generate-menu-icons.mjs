import { copyFileSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { execFileSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'

const icons = {
  show: `
    <rect x="2.5" y="4.5" width="19" height="17" rx="3.5"/>
    <path d="M7.5 2v5m9-5v5M3 10h18"/>
    <circle cx="12" cy="15.75" r="2.25" fill="#e5484d" stroke="none"/>`,
  settings: `
    <circle cx="12" cy="12" r="3.5"/>
    <path d="m10 2-.6 2.5-2.1 1.2-2.5-.6-2 3.5 1.8 1.9v3L2.8 15.4l2 3.5 2.5-.6 2.1 1.2.6 2.5h4l.6-2.5 2.1-1.2 2.5.6 2-3.5-1.8-1.9v-3l1.8-1.9-2-3.5-2.5.6-2.1-1.2L14 2Z"/>`,
  quit: '<path d="M12 2v9M6 5.5a9 9 0 1 0 12 0"/>',
}

const root = fileURLToPath(new URL('../', import.meta.url))
const cli = join(root, 'node_modules/@tauri-apps/cli/tauri.js')
const output = join(root, 'src-tauri/icons/menu')
mkdirSync(output, { recursive: true })
const scratch = mkdtempSync(join(tmpdir(), 'opencalendar-menu-'))
try {
  const source = join(scratch, 'icon.svg')
  for (const [name, glyph] of Object.entries(icons)) {
    writeFileSync(source, `<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24">
  <g fill="none" stroke="#727d92" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round">${glyph}</g>
</svg>`)
    execFileSync(process.execPath, [cli, 'icon', source, '--output', scratch, '--png', '16'], { cwd: root, stdio: 'pipe' })
    copyFileSync(join(scratch, '16x16.png'), join(output, `${name}.png`))
  }
} finally {
  rmSync(scratch, { recursive: true, force: true })
}
