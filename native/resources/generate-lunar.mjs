import { writeFileSync } from 'node:fs'

// Match calendar.ts's Intl calendar. Include the adjacent days in six-week grids.
const calendar = new Intl.DateTimeFormat('zh-CN-u-ca-chinese', {
  timeZone: 'UTC', month: 'long', day: 'numeric',
})
const starts = []
for (let t = Date.UTC(1900, 10, 1); t < Date.UTC(2100, 2, 1); t += 86400000) {
  const parts = calendar.formatToParts(t)
  if (parts.find(p => p.type === 'day').value === '1') {
    starts.push(new Date(t).toISOString().slice(0, 10) + ' ' + parts.find(p => p.type === 'month').value)
    t += 28 * 86400000
  }
}
writeFileSync(new URL('./lunar-months.txt', import.meta.url), starts.join('\n') + '\n')
