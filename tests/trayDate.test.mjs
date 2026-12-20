import assert from 'node:assert/strict'
import { readFile } from 'node:fs/promises'
import test from 'node:test'
import ts from 'typescript'

const source = await readFile(
  new URL('../src/renderer/src/trayDate.ts', import.meta.url),
  'utf8',
)
const { outputText } = ts.transpileModule(source, {
  compilerOptions: {
    module: ts.ModuleKind.ESNext,
    target: ts.ScriptTarget.ES2022,
  },
})
const { formatTrayDate, trayClockPattern, trayClockLines } = await import(
  `data:text/javascript;base64,${Buffer.from(outputText).toString('base64')}`
)

test('自定义图标一次保留完整日期时间和分隔符', () => {
  assert.deepEqual(trayClockLines('20'), ['20'])
  assert.deepEqual(trayClockLines('2026-12-20'), ['2026-', '12-20'])
  assert.deepEqual(trayClockLines('20261220123456'), ['2026', '1220', '1234', '56'])
  for (const text of ['2026-12-20 12:34:56', '2026年12月20日 星期日 23:59:59', '12:00:01']) {
    assert.equal(trayClockLines(text).join(''), text.replaceAll(' ', ''))
  }
})

test('悬停格式未填写或只含空格时保留原始日期提示', () => {
  const date = new Date(2026, 0, 4)
  for (const format of ['', '   ']) {
    assert.equal(formatTrayDate(format, date), '日历 · 2026-01-04')
  }
})

test('自定义悬停日期支持补零、中文星期和自定义分隔符', () => {
  const date = new Date(2026, 0, 4)
  assert.equal(formatTrayDate('YYYY年M月D日（dddd）', date), '2026年1月4日（星期日）')
  assert.equal(formatTrayDate('YY/MM/DD · ddd', date), '26/01/04 · 周日')
})

test('24 小时制支持补零和非补零，区分月份和分钟', () => {
  const date = new Date(2026, 0, 4, 0, 5, 9)
  assert.equal(formatTrayDate('MM/DD ddd HH:mm:ss', date), '01/04 周日 00:05:09')
  assert.equal(formatTrayDate('M月D日 H时m分s秒', date), '1月4日 0时5分9秒')
})

test('跨年最后一秒到次日零点时日期、星期和时钟同步变化', () => {
  const format = 'YYYY-MM-DD dddd HH:mm:ss'
  assert.equal(
    formatTrayDate(format, new Date(2026, 11, 31, 23, 59, 59)),
    '2026-12-31 星期四 23:59:59',
  )
  assert.equal(formatTrayDate(format, new Date(2027, 0, 1)), '2027-01-01 星期五 00:00:00')
})

test('原生时钟使用 chrono 格式，替换中文星期并转义百分号', () => {
  const date = new Date(2026, 0, 4)
  assert.equal(trayClockPattern('   ', date), '%Y-%m-%d %H:%M:%S')
  assert.equal(
    trayClockPattern('YYYY年M月D日 dddd HH:mm:ss 100%', date),
    '%Y年%-m月%-d日 星期日 %H:%M:%S 100%%',
  )
  assert.equal(
    trayClockPattern('YY/MM/DD ddd H:m:s', new Date(2026, 0, 5)),
    '%y/%m/%d 周一 %-H:%-M:%-S',
  )
})
