import assert from 'node:assert/strict'
import { readFile } from 'node:fs/promises'
import test from 'node:test'
import ts from 'typescript'

const source = await readFile(
  new URL('../src/renderer/src/ical.ts', import.meta.url),
  'utf8',
)
const { outputText } = ts.transpileModule(source, {
  compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2022 },
})
const moduleText = outputText.replace("'ical.js'", JSON.stringify(import.meta.resolve('ical.js')))
const { parseHolidayCalendar } = await import(
  `data:text/javascript;base64,${Buffer.from(moduleText).toString('base64')}`
)
const calendar = (...events) => [
  'BEGIN:VCALENDAR',
  'VERSION:2.0',
  'X-WR-CALNAME:假日',
  ...events.flatMap(event => ['BEGIN:VEVENT', ...event, 'END:VEVENT']),
  'END:VCALENDAR',
].join('\r\n')

test('Apple 全天假日支持折行、转义、休班、多日和跨年，重复条目只保留一次', () => {
  const holiday = [
    'UID:holiday',
    'SUMMARY;LANGUAGE=zh_CN:元旦',
    ' （休）',
    'DTSTART;VALUE=DATE:20261231',
    'DTEND;VALUE=DATE:20270104',
  ]
  const feed = calendar(
    ['SUMMARY:元旦（班）', 'DTSTART;VALUE=DATE:20270109'],
    holiday,
    holiday,
    ['SUMMARY:节日\\,纪念日', 'DTSTART;VALUE=DATE:20261231'],
    ['SUMMARY:会议', 'DTSTART:20261231T170000Z'],
  )
  assert.deepEqual(parseHolidayCalendar(feed, 2026), {
    name: '假日',
    events: [
      { title: '元旦（休）', startDate: '2026-12-31', endDate: '2027-01-03' },
      { title: '节日,纪念日', startDate: '2026-12-31', endDate: '2026-12-31' },
      { title: '元旦（班）', startDate: '2027-01-09', endDate: '2027-01-09' },
    ],
  })
})

test('年度规则按指定星期计算，排除 EXDATE，RDATE 补入同样时长的假期', () => {
  const feed = calendar([
    'SUMMARY:五月的最后一个星期一',
    'DTSTART;VALUE=DATE:20250526',
    'DURATION:P2D',
    'RRULE:FREQ=YEARLY;COUNT=4;BYDAY=-1MO;BYMONTH=5',
    'EXDATE;VALUE=DATE:20260525,20270531',
    'RDATE;VALUE=DATE:20260601',
  ])
  assert.deepEqual(parseHolidayCalendar(feed, 2026).events.map(event => event.endDate),
    ['2025-05-27', '2026-06-02', '2028-05-30'])
})

test('按月内第几个星期重复的节日支持两种写法，并保留更早的截止日', () => {
  for (const weekday of ['BYDAY=4TH', 'BYDAY=TH;BYSETPOS=4']) {
    const feed = calendar([
      'SUMMARY:感恩节',
      'DTSTART;VALUE=DATE:20261126',
      `RRULE:FREQ=YEARLY;BYMONTH=11;${weekday};UNTIL=20281123`,
    ])
    assert.deepEqual(parseHolidayCalendar(feed, 2026).events.map(event => event.startDate),
      ['2026-11-26', '2027-11-25', '2028-11-23'])
  }
})

test('省略 VALUE=DATE 的八位日期按全天处理，跳过缺少起始日和带具体时间的事件', () => {
  const feed = calendar(
    ['SUMMARY:无起始日', 'DTEND:20270102'],
    ['SUMMARY:会议', 'DTSTART:20261231T100000Z'],
    ['SUMMARY:跨年', 'DTSTART:20261231', 'DTEND:20270103',
      'RRULE:FREQ=YEARLY;COUNT=4', 'EXDATE:20271231,20281231'],
  )
  assert.deepEqual(parseHolidayCalendar(feed, 2026).events, [
    { title: '跨年', startDate: '2026-12-31', endDate: '2027-01-02' },
    { title: '跨年', startDate: '2029-12-31', endDate: '2030-01-02' },
  ])
})

test('同日事件的修改和取消按 UID 隔离，保留单独的 RDATE 和起始日', () => {
  const feed = calendar(
    ['UID:a', 'SUMMARY:A', 'DTSTART;VALUE=DATE:20260101', 'RRULE:FREQ=YEARLY;COUNT=3'],
    ['UID:a', 'RECURRENCE-ID;VALUE=DATE:20270101', 'STATUS:CANCELLED'],
    ['UID:a', 'RECURRENCE-ID;VALUE=DATE:20280101', 'SUMMARY:顺延', 'DTSTART;VALUE=DATE:20280103'],
    ['UID:b', 'SUMMARY:B', 'DTSTART;VALUE=DATE:20270101', 'RDATE;VALUE=DATE:20280101'],
    ['UID:c', 'SUMMARY:已取消', 'DTSTART;VALUE=DATE:20260102', 'STATUS:CANCELLED'],
  )
  assert.deepEqual(parseHolidayCalendar(feed, 2026).events.map(event => event.title),
    ['A', 'B', 'B', '顺延'])
})

test('无限年循环只展开到未来十年', () => {
  const feed = calendar(['SUMMARY:元旦', 'DTSTART;VALUE=DATE:20260101', 'RRULE:FREQ=YEARLY'])
  assert.equal(parseHolidayCalendar(feed, 2026).events.at(-1).startDate, '2036-01-01')
})

test('超长间隔与范围内无匹配的重复规则只保留起始日', () => {
  for (const rule of [
    'FREQ=DAILY;INTERVAL=99999999',
    'FREQ=WEEKLY;INTERVAL=99999999',
    'FREQ=YEARLY;BYMONTH=2;BYDAY=MO,TU,WE,TH,FR,SA,SU;BYMONTHDAY=30',
  ]) {
    const feed = calendar(['SUMMARY:元旦', 'DTSTART;VALUE=DATE:20260101', `RRULE:${rule}`])
    assert.deepEqual(parseHolidayCalendar(feed, 2026).events.map(event => event.startDate),
      ['2026-01-01'])
  }
})

test('闰日的周年仅在闰年出现，不会移到 3 月 1 日', () => {
  for (const suffix of ['', ';BYMONTH=2', ';BYMONTH=2;BYMONTHDAY=29']) {
    const feed = calendar([
      'SUMMARY:闰日',
      'DTSTART;VALUE=DATE:20240229',
      `RRULE:FREQ=YEARLY;COUNT=3${suffix}`,
    ])
    assert.deepEqual(parseHolidayCalendar(feed, 2026).events.map(event => event.startDate),
      ['2024-02-29', '2028-02-29', '2032-02-29'])
  }
})

test('拒绝网页、无效日期、倒置区间、空日历与仅有定时事件的源', () => {
  for (const invalid of [
    '<html>Not a calendar</html>',
    calendar(['SUMMARY:假期', 'DTSTART;VALUE=DATE:20260230']),
    calendar(['SUMMARY:假期', 'DTSTART;VALUE=DATE:20260101T150000Z']),
    calendar(['SUMMARY:假期', 'DTSTART;VALUE=DATE:20260102', 'DTEND;VALUE=DATE:20260101']),
    calendar(['SUMMARY:假期', 'DTSTART;VALUE=DATE:20260102', 'RRULE:FREQ=SECONDLY']),
  ]) {
    assert.throws(() => parseHolidayCalendar(invalid), /无法解析/)
  }
  for (const empty of [calendar(), calendar(['SUMMARY:会议', 'DTSTART:20260101T120000Z'])]) {
    assert.throws(() => parseHolidayCalendar(empty), /全天节日/)
  }
})
