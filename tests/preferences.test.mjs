import assert from 'node:assert/strict'
import { readFile } from 'node:fs/promises'
import test from 'node:test'
import ts from 'typescript'

const source = await readFile(
  new URL('../src/renderer/src/preferences.ts', import.meta.url),
  'utf8',
)
const { outputText } = ts.transpileModule(source, {
  compilerOptions: {
    module: ts.ModuleKind.ESNext,
    target: ts.ScriptTarget.ES2022,
  },
})
const { parsePreferences, readPreferences, savePreferences, preferencesKey } =
  await import(
    `data:text/javascript;base64,${Buffer.from(outputText).toString('base64')}`
  )

const defaults = {
  windowBackground: 'glass',
  timeZone: '',
  holidaysEnabled: true,
  removedAppleCalendarUrls: [],
  autoCheckUpdates: true,
  weekStart: 'sunday',
  showLunar: true,
  showBadges: true,
  showAlmanac: true,
  almanacSource: 'local',
  trayStyle: 'original',
  trayFormat: '',
  trayClock: false,
  trayClockFormat: '',
  trayBackground: '',
  trayForeground: '',
}

test('全局底色默认渐变玻璃，保留已选纯白、自定义颜色和托盘设置', () => {
  for (const windowBackground of ['#ffffff', '#112b4f', 'glass']) {
    const raw = JSON.stringify({ windowBackground, trayBackground: '#fedcba' })
    assert.deepEqual(parsePreferences(raw), { ...defaults, windowBackground, trayBackground: '#fedcba' })
  }
  assert.equal(parsePreferences('{"windowBackground":"invalid"}').windowBackground, 'glass')
})

test('已移除的 Apple 预设只接受字符串数组，无效数据不影响其他偏好', () => {
  const url = 'https://calendars.icloud.com/holidays/jp_ja.ics'
  const saved = JSON.stringify({ removedAppleCalendarUrls: [url] })
  assert.deepEqual(parsePreferences(saved).removedAppleCalendarUrls, [url])
  for (const removedAppleCalendarUrls of [url, [url, null]]) {
    const raw = JSON.stringify({ removedAppleCalendarUrls, holidaysEnabled: false })
    assert.deepEqual(parsePreferences(raw), { ...defaults, holidaysEnabled: false })
  }
})

test('时区与年度放假安排独立保存，未知时区跟随系统', () => {
  assert.deepEqual(parsePreferences('{"timeZone":"Asia/Shanghai","holidaysEnabled":false}'), {
    ...defaults, timeZone: 'Asia/Shanghai', holidaysEnabled: false,
  })
  assert.deepEqual(parsePreferences('{"timeZone":"Invalid/City","holidaysEnabled":"false"}'), defaults)
})

test('显示设置兼容旧数据、损坏缓存和无效字段', () => {
  for (const raw of [null, 'broken', 'null', '42', '[]', '{}']) {
    assert.deepEqual(parsePreferences(raw), defaults)
  }
  assert.deepEqual(
    parsePreferences('{"showLunar":false,"showBadges":"false"}'),
    { ...defaults, showLunar: false },
  )
})

test('黄历默认开启本地计算，无效数据源不影响显示开关', () => {
  assert.deepEqual(parsePreferences('{"showAlmanac":"false","almanacSource":"unknown"}'), defaults)
  assert.deepEqual(parsePreferences('{"showAlmanac":false,"almanacSource":42}'), {
    ...defaults, showAlmanac: false,
  })
})

test('旧配置默认自动检查更新，关闭后保留选择', () => {
  assert.equal(parsePreferences('{"autoCheckUpdates":false}').autoCheckUpdates, false)
  assert.equal(parsePreferences('{"autoCheckUpdates":"false"}').autoCheckUpdates, true)
})

test('每周默认从周日开始，可设置为周一', () => {
  assert.equal(parsePreferences('{"weekStart":"monday"}').weekStart, 'monday')
  assert.equal(parsePreferences('{"weekStart":"saturday"}').weekStart, 'sunday')
  assert.equal(parsePreferences('{"showBadges":true}').weekStart, 'sunday')
})

test('托盘样式和日期格式独立读取，无效字段单独恢复默认值', () => {
  for (const trayStyle of ['original', 'day', 'monthDay', 'weekday']) {
    const raw = JSON.stringify({ trayStyle, trayFormat: 'M月D日 ddd' })
    assert.deepEqual(parsePreferences(raw), {
      ...defaults, trayStyle, trayFormat: 'M月D日 ddd',
    })
  }
  assert.deepEqual(
    parsePreferences('{"trayStyle":"unknown","trayFormat":"YYYY/MM/DD"}'),
    { ...defaults, trayFormat: 'YYYY/MM/DD' },
  )
  assert.deepEqual(
    parsePreferences('{"trayStyle":"weekday","trayFormat":42}'),
    { ...defaults, trayStyle: 'weekday' },
  )
  const limit = '日'.repeat(32)
  assert.equal(parsePreferences(JSON.stringify({ trayFormat: limit })).trayFormat, limit)
  assert.equal(parsePreferences(JSON.stringify({ trayFormat: limit + '日' })).trayFormat, '')
})

test('托盘时钟开关只接受布尔值，格式最长 48 个字符', () => {
  const limit = '日'.repeat(48)
  assert.deepEqual(
    parsePreferences(JSON.stringify({ trayClock: true, trayClockFormat: limit })),
    { ...defaults, trayClock: true, trayClockFormat: limit },
  )
  assert.deepEqual(
    parsePreferences(JSON.stringify({ trayClock: true, trayClockFormat: limit + '日' })),
    { ...defaults, trayClock: true },
  )
  assert.deepEqual(
    parsePreferences('{"trayClock":"true","trayClockFormat":"HH:mm:ss"}'),
    { ...defaults, trayClockFormat: 'HH:mm:ss' },
  )
  assert.deepEqual(parsePreferences('{"trayClockFormat":42}'), defaults)
})

test('托盘默认透明底和自动字色，无效颜色独立恢复默认值', () => {
  assert.deepEqual(parsePreferences('{"trayBackground":"#fff","trayForeground":"#FF00ab"}'),
    { ...defaults, trayForeground: '#FF00ab' })
  assert.deepEqual(parsePreferences('{"trayBackground":"#12284a","trayForeground":42}'),
    { ...defaults, trayBackground: '#12284a' })
})

test('单项设置保留其他选项，保存成功才广播更新', () => {
  const originalWindow = globalThis.window
  const entries = new Map([
    [preferencesKey, '{"showLunar":false,"showBadges":true}'],
  ])
  const notifications = []
  globalThis.window = {
    localStorage: {
      getItem: (key) => entries.get(key) ?? null,
      setItem: (key, value) => entries.set(key, value),
    },
    dispatchEvent: (event) => notifications.push(event.type),
  }
  try {
    const tray = {
      windowBackground: '#e2fbff',
      trayStyle: 'monthDay',
      trayFormat: 'M月D日 ddd',
      trayClock: true,
      trayClockFormat: 'HH:mm:ss',
      trayBackground: '#143057',
      trayForeground: '#ffffff',
    }
    savePreferences(tray)
    assert.deepEqual(readPreferences(), { ...defaults, ...tray, showLunar: false })
    assert.deepEqual(notifications, ['calendar-preferences-changed'])
    const display = { showBadges: false, showAlmanac: false, almanacSource: 'tianapi' }
    savePreferences(display)
    const saved = { ...defaults, ...tray, showLunar: false, ...display }
    assert.deepEqual(readPreferences(), saved)
    assert.equal(notifications.length, 2)
    globalThis.window.localStorage.setItem = () => {
      throw new Error('Storage unavailable')
    }
    assert.throws(
      () => savePreferences({ showLunar: true }),
      /Storage unavailable/,
    )
    assert.deepEqual(readPreferences(), saved)
    assert.equal(notifications.length, 2)
  } finally {
    globalThis.window = originalWindow
  }
})

test('无法读取本地存储时月历仍可使用默认设置', () => {
  const originalWindow = globalThis.window
  globalThis.window = {
    get localStorage() {
      throw new Error('Access denied')
    },
  }
  try {
    assert.deepEqual(readPreferences(), defaults)
  } finally {
    globalThis.window = originalWindow
  }
})
