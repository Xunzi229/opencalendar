import { readFileSync, writeFileSync, mkdirSync, mkdtempSync, copyFileSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { spawnSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'

// Outline numerals avoid platform font differences when regenerating assets.
const digits = [
  'M25 5C2 5 2 71 25 71C48 71 48 5 25 5Z',
  'M12 18L27 5V71M12 71H42',
  'M5 18C10 -1 43 0 43 21C43 35 10 48 5 71H45',
  'M5 10C25 -3 46 6 42 24C40 34 30 37 21 37M21 37C49 34 53 73 25 73C15 73 9 70 4 65',
  'M35 71V5L3 49H47',
  'M43 5H9L6 35C44 22 55 65 31 72C20 75 10 71 4 66',
  'M41 8C9 -6 0 30 5 57C10 83 46 77 45 52C44 29 11 30 5 48',
  'M4 5H46L17 71',
  'M25 36C-4 28 3 3 25 4C47 3 54 28 25 36C-7 44 0 74 25 73C50 74 57 44 25 36Z',
  'M8 68C40 82 49 46 44 19C39 -7 3 -1 4 24C5 47 38 46 44 28',
]
// A 12 × 18 grid keeps the same stroke and proportions for one or two tray digits.
const trayDigits = [
  'M6 1.45C2.9 1.45 1.5 4.2 1.5 9S2.9 16.55 6 16.55S10.5 13.8 10.5 9S9.1 1.45 6 1.45Z',
  'M1.5 5.5L7 1.5H7.5V17.9',
  'M1.55 5.7C1.8 0.1 10.3 -0.2 10.3 5.2C10.3 8.3 7.6 10.2 1.5 15.8V16.4H11.5',
  'M1.6 5.3C1.8 0.1 10 0 10 5C10 7.6 7.9 8.6 5.9 8.6H4.2H6C12 8.6 12.1 16.6 6 16.6C3.3 16.6 1.7 15.3 1.3 12.9',
  'M8.1 17.8V1.5H7.5L1 12H12',
  'M11 1.6H2.6L1.8 9C4.2 6.1 10.6 6.6 10.6 11.8C10.6 17.7 2.6 18.1 1.4 13.3',
  'M10.1 4.6C9.3 0 1.5 -0.3 1.5 9C1.5 19.8 10.5 17.6 10.5 11.9C10.5 6.3 2.4 5.8 1.6 11.6',
  'M.5 1.6H10.6V2.1L3.5 17.4',
  'M6 8.6C.3 8.6 .4 1.45 6 1.45S11.7 8.6 6 8.6C0 8.6 0 16.55 6 16.55S12 8.6 6 8.6Z',
  'M1.9 13.4C2.7 18 10.5 18.3 10.5 9C10.5 -1.8 1.5 .4 1.5 6.1C1.5 11.7 9.6 12.2 10.4 6.4',
]
const root = fileURLToPath(new URL('../', import.meta.url))
const cli = join(root, 'node_modules/@tauri-apps/cli/tauri.js')
const base = readFileSync(join(root, 'src/renderer/public/calendar-icon.svg'), 'utf8')
const publicDir = join(root, 'src/renderer/public/date-icons')
const trayDir = join(root, 'src-tauri/icons/dates')
mkdirSync(publicDir, { recursive: true })
mkdirSync(trayDir, { recursive: true })
const scratch = mkdtempSync(join(tmpdir(), 'opencalendar-dates-'))
try {
  for (let day = 1; day <= 31; day++) {
    const chars = String(day).split('')
    const width = chars.length === 1 ? 50 : 116
    const paths = chars.map((n, i) => `<path transform="translate(${i * 66} 0)" d="${digits[Number(n)]}"/>`).join('')
    const mark = `<g transform="translate(${512 - width * 2} 429) scale(4)" fill="none" stroke="#292a33" stroke-width="9" stroke-linecap="round" stroke-linejoin="round">${paths}</g>`
    const svg = base.replace(/<g fill="url\(#ink\)">[\s\S]*?<\/g>/, mark)
    const path = join(publicDir, `${day}.svg`)
    writeFileSync(path, svg)
    // Keep the glass highlights behind the numerals legible at 16–22px.
    const trayPaths = chars.map((n, i) =>
      `<path transform="translate(${chars.length === 1 ? 10 : 3 + i * 14} 10)" d="${trayDigits[Number(n)]}"/>`
    ).join('')
    const traySvg = `<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32" viewBox="0 0 32 32">
  <title>日历 · ${day}日</title>
  <defs>
    <linearGradient id="glass" x2="100%" y2="100%">
      <stop stop-color="#ffffff"/>
      <stop offset=".4" stop-color="#d2ebff"/>
      <stop offset=".7" stop-color="#ded9ff"/>
      <stop offset="1" stop-color="#bdf4f1"/>
    </linearGradient>
  </defs>
  <rect width="32" height="32" rx="4" fill="url(#glass)"/>
  <rect x=".5" y=".5" width="31" height="31" rx="3.5" fill="none" stroke="#fff" stroke-opacity=".65"/>
  <path d="M4 0H28Q32 0 32 4V5H0V4Q0 0 4 0Z" fill="#e5484d"/>
  <g fill="none" stroke="#15161a" stroke-width="2.8" stroke-linejoin="round">${trayPaths}</g>
</svg>`
    const trayPath = join(scratch, `${day}.svg`)
    writeFileSync(trayPath, traySvg)
    // 64px gives Windows exact 4x / 2x sources for 16px / 32px tray icons.
    const result = spawnSync(process.execPath, [cli, 'icon', trayPath, '--output', scratch, '--png', '64'], { cwd: root, encoding: 'utf8' })
    if (result.error) throw result.error
    if (result.status !== 0) throw new Error(result.stderr || result.stdout)
    copyFileSync(join(scratch, '64x64.png'), join(trayDir, `${day}.png`))
  }
} finally {
  rmSync(scratch, { recursive: true, force: true })
}
console.log('Generated 31 calendar dates for the tray and app header.')
