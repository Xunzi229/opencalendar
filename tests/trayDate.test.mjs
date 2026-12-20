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
const { formatTrayDate } = await import(
  `data:text/javascript;base64,${Buffer.from(outputText).toString('base64')}`
)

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

test('跨年按本地日期同步更新年月日和星期', () => {
  const format = 'YYYY-MM-DD ddd'
  assert.equal(formatTrayDate(format, new Date(2026, 11, 31, 23, 59)), '2026-12-31 周四')
  assert.equal(formatTrayDate(format, new Date(2027, 0, 1)), '2027-01-01 周五')
})
