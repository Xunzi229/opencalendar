import { existsSync, readdirSync, readFileSync, writeFileSync } from 'node:fs'
import { loadRenderer } from './load-renderer.mjs'

const { parseHolidayFeed } = await loadRenderer('holidaySync')

const source = new URL('../holidays/', import.meta.url)
const output = new URL('../holidays.json', import.meta.url)
const years = readdirSync(source).filter(name => /^\d{4}$/.test(name)).sort()
if (!years.length) throw new Error('未找到年度节假日配置')

// 保留年度文件的排版，汇总为已发布客户端使用的 Years 格式。
const entries = years.map(year => {
  const file = new URL(`${year}/holidays.json`, source)
  const text = readFileSync(file, 'utf8').trim().replaceAll('\r\n', '\n')
  try {
    parseHolidayFeed({ Years: { [year]: JSON.parse(text) } })
  } catch (cause) {
    throw new Error(`${year} 年节假日配置无效`, { cause })
  }
  return `    "${year}": ${text.replaceAll('\n', '\n    ')}`
})
const feed = `{\n  "Years": {\n${entries.join(',\n')}\n  }\n}\n`
const current = existsSync(output) && readFileSync(output, 'utf8').replaceAll('\r\n', '\n')
if (current !== feed) {
  if (process.argv.includes('--check'))
    throw new Error('holidays.json 未同步，请运行 npm run holidays')
  writeFileSync(output, feed)
}
