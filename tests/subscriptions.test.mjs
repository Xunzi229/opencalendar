import assert from 'node:assert/strict'
import { readFile } from 'node:fs/promises'
import test from 'node:test'
import ts from 'typescript'

async function loadModule(file) {
  const source = await readFile(new URL(`../src/renderer/src/${file}.ts`, import.meta.url), 'utf8')
  const { outputText } = ts.transpileModule(source, {
    compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2022 },
  })
  const code = outputText.replace("'ical.js'", JSON.stringify(import.meta.resolve('ical.js')))
  return import(`data:text/javascript;base64,${Buffer.from(code).toString('base64')}`)
}

const { parseHolidayCalendar } = await loadModule('ical')
const { buildMonthDays } = await loadModule('calendar')
const {
  appleCalendars, createSubscriptions, normalizeSubscriptionUrl, subscriptionGroups, subscriptionKey,
  subscriptionMonth,
} = await loadModule('subscriptions')
const [first, second] = appleCalendars
const feed = [
  'BEGIN:VCALENDAR', 'VERSION:2.0', 'X-WR-CALNAME:跨年假期',
  'BEGIN:VEVENT', 'UID:new-year', 'SUMMARY;LANGUAGE=zh_CN:元旦',
  'DTSTART;VALUE=DATE:20261231', 'DTEND;VALUE=DATE:20270103',
  'END:VEVENT', 'END:VCALENDAR',
].join('\r\n')

function setup() {
  const data = new Map()
  const storage = { getItem: key => data.get(key) ?? null, setItem: (key, value) => data.set(key, value) }
  const calls = []
  const source = { text: feed, time: Date.parse('2026-12-31T15:59Z') }
  const open = () => createSubscriptions(storage, async (url) => {
    calls.push(url)
    if (!source.text) throw new Error('断网')
    return parseHolidayCalendar(source.text, 2026)
  }, () => source.time)
  return { open, storage, calls, source }
}

test('webcal 转换后保留查询参数，重复地址和不支持的协议不触发下载', async () => {
  const { open, calls } = setup()
  const store = open()
  const url = 'https://example.org/events?region=cn'
  const input = ' WEBCAL://EXAMPLE.org/events?region=cn#holiday '
  assert.equal(normalizeSubscriptionUrl(input), url)
  await store.add({ ...first, url: input, name: '' })
  assert.equal(store.read()[0].name, '跨年假期')
  await assert.rejects(store.add({ ...first, url }), /已订阅/)
  for (const invalid of ['http://example.org/', 'file:///events.ics', 'https://', 'https://user:pw@example.org/']) {
    await assert.rejects(store.add({ ...first, url: invalid }))
  }
  assert.deepEqual(calls, [url])
})

test('跨年议程保留不同来源的同名节日，隐藏日历不展示也不自动更新', async () => {
  const { open, source, calls } = setup()
  const store = open()
  await store.add(first)
  await store.add(second)
  const agenda = date => subscriptionGroups(store.read(), date)
  assert.deepEqual(agenda('2027-01-02').map(item => [item.name, item.color]), [
    [first.name, first.color], [second.name, second.color],
  ])
  assert.deepEqual(agenda('2027-01-03'), [])
  store.update(first.url, { enabled: false })
  assert.deepEqual(agenda('2026-12-31').map(item => item.name), [second.name])
  source.time += 86400000
  await store.check()
  assert.deepEqual(calls, [first.url, second.url, second.url])
})

test('相邻月份的日期格展示订阅，本月列表只列相交事件并定位到月内首日', async () => {
  const { open, source } = setup()
  source.text = feed.replace('END:VCALENDAR', [
    'BEGIN:VEVENT', 'SUMMARY:年末', 'DTSTART;VALUE=DATE:20261230', 'END:VEVENT',
    'BEGIN:VEVENT', 'SUMMARY:纪念日', 'DTSTART;VALUE=DATE:20270102', 'END:VEVENT',
    'BEGIN:VEVENT', 'SUMMARY:月初', 'DTSTART;VALUE=DATE:20270201', 'END:VEVENT',
    'END:VCALENDAR',
  ].join('\r\n'))
  const store = open()
  await store.add(first)
  const today = new Date(2027, 0, 1)
  const january = subscriptionMonth(store.read(), buildMonthDays(2027, 1, {}, today))
  assert.deepEqual(january.month.map(event => [event.title, event.jumpDate]), [
    ['元旦', '2027-01-01'], ['纪念日', '2027-01-02'],
  ])
  assert.equal(january.byDate.get('2026-12-30')[0].title, '年末')
  assert.equal(january.byDate.get('2027-02-01')[0].title, '月初')
  assert.deepEqual(january.byDate.get('2027-01-02').map(event => event.title), ['元旦', '纪念日'])
  const groups = subscriptionGroups(store.read(), '2027-01-02')
  assert.equal(groups.length, 1)
  assert.deepEqual(groups[0].events.map(event => event.title), ['元旦', '纪念日'])
  assert.equal(january.byDate.has('2027-01-03'), false)
  const december = subscriptionMonth(store.read(), buildMonthDays(2026, 12, {}, today))
  assert.deepEqual(december.month.map(event => event.jumpDate), ['2026-12-30', '2026-12-31'])
})

test('同日手动刷新合并请求并保留个性化设置，删除后其他窗口重读同步', async () => {
  const { open, source, calls } = setup()
  const settings = open()
  const calendar = open()
  await settings.add(first)
  settings.update(first.url, { name: '我的假日', color: second.color })
  source.text = feed.replace('元旦', '新年')
  await Promise.all([settings.sync(first.url), settings.sync(first.url)])
  assert.equal(calls.length, 2)
  calendar.reload()
  const [item] = calendar.read()
  assert.equal(item.name, '我的假日')
  assert.equal(item.color, second.color)
  assert.deepEqual(item.events.map(event => event.title), ['新年'])
  settings.remove(first.url)
  calendar.reload()
  assert.deepEqual(calendar.read(), [])
})

test('跨窗口重读仅在存储内容变更时通知，未变化时复用原快照', async () => {
  const { open } = setup()
  const settings = open()
  await settings.add(first)
  const calendar = open()
  const initial = calendar.read()
  let changes = 0
  const unsubscribe = calendar.subscribe(() => changes++)
  calendar.reload()
  assert.equal(calendar.read(), initial)
  assert.equal(changes, 0)
  settings.update(first.url, { enabled: false })
  calendar.reload()
  calendar.reload()
  assert.equal(calendar.read()[0].enabled, false)
  assert.equal(changes, 1)
  unsubscribe()
})

test('离线保留成功缓存，重启后按当前时区的自然日检查并在恢复时清除错误', async () => {
  const oldTimezone = process.env.TZ
  try {
    process.env.TZ = 'Asia/Shanghai'
    const { open, source, calls } = setup()
    const store = open()
    await store.add(first)
    const [saved] = store.read()
    source.time = Date.parse('2026-12-31T16:01Z')
    source.text = ''
    await Promise.all([store.check(), store.check()])
    const restarted = open()
    assert.deepEqual(restarted.read()[0], { ...saved, checkedAt: source.time, error: '断网' })
    await restarted.check()
    process.env.TZ = 'Pacific/Honolulu'
    source.time = Date.parse('2027-01-01T09:59Z')
    await restarted.check()
    assert.equal(calls.length, 2)
    source.time = Date.parse('2027-01-01T10:01Z')
    source.text = feed
    await restarted.check()
    assert.equal(calls.length, 3)
    assert.equal(restarted.read()[0].error, undefined)
    assert.equal(restarted.read()[0].updatedAt, source.time)
  } finally {
    if (oldTimezone === undefined) delete process.env.TZ
    else process.env.TZ = oldTimezone
  }
})

test('错误响应不替换已有事件，缓存损坏时仅丢弃无效订阅', async () => {
  const { open, source, storage } = setup()
  const store = open()
  await store.add(first)
  const [saved] = store.read()
  source.text = '<html>not a calendar</html>'
  await assert.rejects(store.sync(first.url), /无法解析/)
  assert.deepEqual(open().read()[0].events, saved.events)
  storage.setItem(subscriptionKey, JSON.stringify([
    null, saved, { ...saved, events: [null] }, { ...saved, url: 'https://[' },
  ]))
  assert.deepEqual(open().read(), [saved])
  storage.setItem(subscriptionKey, '{broken')
  assert.deepEqual(open().read(), [])
})

test('写入失败时保留原订阅，不广播未保存的更改', async () => {
  const { open, storage } = setup()
  const store = open()
  let changes = 0
  const unsubscribe = store.subscribe(() => changes++)
  await store.add(first)
  storage.setItem = () => { throw new Error('quota') }
  assert.throws(() => store.remove(first.url), /无法保存/)
  await assert.rejects(store.add(second), /无法保存/)
  assert.deepEqual(store.read(), open().read())
  assert.equal(changes, 1)
  unsubscribe()
})
