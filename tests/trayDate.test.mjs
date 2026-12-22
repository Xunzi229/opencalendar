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
const { formatTrayDate, trayClockPattern, isDarkColor, trayPresetText, trayPreview } = await import(
  `data:text/javascript;base64,${Buffer.from(outputText).toString('base64')}`
)

test('恢复浅色渐变玻璃后，菜单栏原始样式交还原生日期图标', () => {
  assert.equal(trayPreview('original', new Date(2026, 0, 4), 'glass', false), null)
})

test('菜单栏时间预览使用所选时区的日期、星期和时分秒', () => {
  const instant = new Date('2026-12-31T19:00:42Z')
  const format = 'YYYY-MM-DD ddd HH:mm:ss'
  assert.equal(formatTrayDate(format, instant, 480), '2027-01-01 周五 03:00:42')
  assert.equal(formatTrayDate(format, instant, 0), '2026-12-31 周四 19:00:42')
})

test('菜单栏预设以单行文字显示日号、月日和星期', () => {
  const date = new Date(2026, 0, 4)
  assert.equal(trayPresetText('day', date), '4')
  assert.equal(trayPresetText('monthDay', date), '1/4')
  assert.equal(trayPresetText('weekday', date), '周日')
})

test('自动字色能区分深色、浅色和不同亮度的彩色背景', () => {
  assert.equal(isDarkColor('#15161a'), true)
  assert.equal(isDarkColor('#FFFFFF'), false)
  assert.equal(isDarkColor('#0000ff'), true)
  assert.equal(isDarkColor('#00ff00'), false)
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
