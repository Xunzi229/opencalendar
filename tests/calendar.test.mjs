import assert from 'node:assert/strict'
import test from 'node:test'
import { loadRenderer } from '../scripts/load-renderer.mjs'

const {
  getHolidayRange, addMonths, buildHolidayMap, buildCalendarHolidayMap, weekDaysFor,
  buildMonthDays, getCountdown, getLunarDate, parseDate, calendarForDate, calendarClock, syncCalendarDate, formatHolidayRange,
} = await loadRenderer('calendar')
const { holidayRangesByYear } = await loadRenderer('holidayData')
const { getLocalAlmanac } = await loadRenderer('localAlmanac')

test('离线黄历按选中日期计算宜忌，干支与生肖在春节切换', () => {
  const eve = getLocalAlmanac(2026, 2, 16)
  assert.equal(eve.ganzhiYear, '乙巳年')
  assert.equal(eve.zodiac, '蛇')
  const newYear = getLocalAlmanac(2026, 2, 17)
  assert.equal(newYear.ganzhiYear, '丙午年')
  assert.equal(newYear.zodiac, '马')
  assert.match(newYear.good, /祭祀/)
  assert.equal(newYear.bad, '嫁娶 入宅')
})

test('同一时刻按所选时区跨年，正确处理夏令时和非整点偏移', () => {
  const instant = new Date('2026-12-31T19:00:42Z')
  assert.deepEqual(calendarClock(instant, 'Asia/Shanghai'), { dateKey: '2027-01-01', offsetMinutes: 480 })
  assert.deepEqual(calendarClock(instant, 'America/New_York'), { dateKey: '2026-12-31', offsetMinutes: -300 })
  assert.equal(calendarClock(instant, 'Asia/Kathmandu').offsetMinutes, 345)
  assert.equal(calendarClock(new Date('2026-07-01T12:00:00Z'), 'America/New_York').offsetMinutes, -240)
})

test('关闭年度配置时相邻年份不会自动补入放假或补班数据', () => {
  const days = buildCalendarHolidayMap(2026, {})
  assert.deepEqual(days, {})
  assert.equal(getCountdown(parseDate('2026-12-31'), days), null)
})

test('农历使用真实日期，正确显示春节、中秋及闰月', () => {
  assert.deepEqual(getLunarDate(parseDate('2026-02-17')), { month: '正月', day: '初一', label: '正月' })
  assert.equal(getLunarDate(parseDate('2026-09-25')).day, '十五')
  assert.equal(getLunarDate(parseDate('2026-09-25')).month, '八月')
  assert.equal(getLunarDate(parseDate('2025-07-25')).month, '闰六月')
})

test('运行中切换时区后仍按本地日期显示农历', () => {
  const oldTimezone = process.env.TZ
  try {
    process.env.TZ = 'Asia/Shanghai'
    assert.equal(getLunarDate(new Date(2026, 1, 17, 0)).day, '初一')
    process.env.TZ = 'Pacific/Honolulu'
    assert.equal(getLunarDate(new Date(2026, 1, 17, 23)).day, '初一')
  } finally {
    if (oldTimezone === undefined) delete process.env.TZ
    else process.env.TZ = oldTimezone
  }
})

test('月份切换正确跨年', () => {
  assert.deepEqual(addMonths(2026, 12, 1), { year: 2027, month: 1 })
  assert.deepEqual(addMonths(2026, 1, -1), { year: 2025, month: 12 })
})

test('节日范围合并重复的年月，跨年时保留两端年份', () => {
  assert.equal(formatHolidayRange('2026-06-01', '2026-06-01'), '6月1日')
  assert.equal(formatHolidayRange('2026-02-15', '2026-02-23'), '2月15日至23日')
  assert.equal(formatHolidayRange('2026-09-30', '2026-10-01'), '9月30日至10月1日')
  assert.equal(formatHolidayRange('2026-12-31', '2027-01-02'), '2026-12-31 至 2027-01-02')
})

test('选中今天时跨年唤醒直接跟随新日期，同日同步复用原视图', () => {
  const view = calendarForDate('2026-12-31')
  assert.equal(syncCalendarDate(view, '2026-12-31'), view)
  assert.deepEqual(syncCalendarDate(view, '2027-01-03'), {
    todayKey: '2027-01-03', selectedDateKey: '2027-01-03', viewYear: 2027, viewMonth: 1,
  })
})

test('前台跨月保留手选日期和所在月份，托盘重显回到今天', () => {
  const view = calendarForDate('2026-12-31', '2026-12-08')
  const next = syncCalendarDate(view, '2027-01-01')
  assert.deepEqual(next, {
    todayKey: '2027-01-01', selectedDateKey: '2026-12-08', viewYear: 2026, viewMonth: 12,
  })
  assert.deepEqual(calendarForDate(next.todayKey), {
    todayKey: '2027-01-01', selectedDateKey: '2027-01-01', viewYear: 2027, viewMonth: 1,
  })
})

test('浏览其他年月时跨日只更新今天和跟随今天的选中日期', () => {
  const view = { ...calendarForDate('2026-03-31'), viewYear: 2025 }
  assert.deepEqual(syncCalendarDate(view, '2026-04-01'), {
    todayKey: '2026-04-01', selectedDateKey: '2026-04-01', viewYear: 2025, viewMonth: 3,
  })
})

test('月历默认周日开头，切换周一后月初与表头仍对齐', () => {
  const today = parseDate('2026-02-01')
  assert.deepEqual(weekDaysFor(), ['日', '一', '二', '三', '四', '五', '六'])
  assert.deepEqual(weekDaysFor('monday'), ['一', '二', '三', '四', '五', '六', '日'])
  assert.equal(buildMonthDays(2026, 2, {}, today)[0].key, '2026-02-01')
  const monday = buildMonthDays(2026, 2, {}, today, 'monday')
  assert.equal(monday[0].key, '2026-01-26')
  assert.equal(monday[6].key, '2026-02-01')
  assert.equal(buildMonthDays(2024, 1, {}, today, 'sunday')[0].key, '2023-12-31')
  assert.equal(buildMonthDays(2024, 1, {}, today, 'monday')[0].key, '2024-01-01')
})

test('两种起始日都保留六周网格和闰年二月二十九日', () => {
  const today = parseDate('2024-02-29')
  for (const [start, first] of [['sunday', '2024-01-28'], ['monday', '2024-01-29']]) {
    const days = buildMonthDays(2024, 2, {}, today, start)
    assert.equal(days.length, 42)
    assert.equal(days[0].key, first)
    assert.equal(days.filter(day => day.isCurrentMonth).length, 29)
    assert.equal(days.find(day => day.isToday).key, '2024-02-29')
  }
})

test('2027 年按国务院通知标记放假和调休上班', () => {
  const holidays = buildHolidayMap(2027, holidayRangesByYear[2027])
  assert.equal(holidays['2027-01-01'].badge, 'rest')
  assert.equal(holidays['2027-01-03'].badge, 'rest')
  assert.equal(holidays['2027-01-31'].badge, 'work')
  assert.equal(holidays['2027-02-05'].badge, 'rest')
  assert.equal(holidays['2027-02-13'].badge, 'rest')
  assert.equal(holidays['2027-02-14'].badge, 'work')
  assert.equal(holidays['2027-04-03'].badge, 'rest')
  assert.equal(holidays['2027-05-01'].badge, 'rest')
  assert.equal(holidays['2027-05-05'].badge, 'rest')
  assert.equal(holidays['2027-05-08'].badge, 'work')
  assert.equal(holidays['2027-06-09'].badge, 'rest')
  assert.equal(holidays['2027-09-15'].badge, 'rest')
  assert.equal(holidays['2027-09-26'].badge, 'work')
  assert.equal(holidays['2027-10-01'].badge, 'rest')
  assert.equal(holidays['2027-10-07'].badge, 'rest')
  assert.equal(holidays['2027-10-09'].badge, 'work')
  assert.equal(holidays['2027-01-04'], undefined)
})

test('跨年网格中的休息日和补班日保留标记', () => {
  const days = buildMonthDays(2025, 12, buildCalendarHolidayMap(2025, holidayRangesByYear), parseDate('2025-12-31'))
  assert.equal(days.find(day => day.key === '2026-01-01').badge, 'rest')
  assert.equal(days.find(day => day.key === '2026-01-04').badge, 'work')
})

test('跨年安排在相邻两年的月历和详情中一致，远程年份覆盖内置安排', () => {
  const years = {
    2026: [{
      key: 'new-year', name: '元旦', startDate: '2025-12-31', endDate: '2026-01-01',
      workdays: ['2025-12-28'],
    }],
  }
  const december = buildCalendarHolidayMap(2025, years)
  const january = buildCalendarHolidayMap(2026, years)
  assert.equal(december['2025-12-28'].badge, 'work')
  assert.equal(december['2025-12-31'].badge, 'rest')
  assert.deepEqual(december['2025-12-31'], january['2025-12-31'])
  assert.equal(january['2026-01-04'], undefined)
  assert.deepEqual(getCountdown(parseDate('2025-12-28'), december), { name: '2026年元旦', days: 3 })
})

test('今日高亮保留休班标记，日期文案优先展示调休安排', () => {
  const holidays = buildHolidayMap(2026, holidayRangesByYear[2026])
  const workday = buildMonthDays(2026, 2, holidays, new Date(2026, 1, 14, 12))
    .find(day => day.isToday)
  assert.equal(workday.badge, 'work')
  assert.equal(workday.lunar, '补班')
  const restDay = buildMonthDays(2026, 2, holidays, parseDate('2026-02-17'))
    .find(day => day.isToday)
  assert.equal(restDay.badge, 'rest')
  assert.equal(restDay.lunar, '春节')
  const days = buildMonthDays(2026, 2, {}, parseDate('2026-02-14'))
  assert.equal(days.find(day => day.isToday).lunar, '情人节')
  assert.equal(days.find(day => day.key === '2026-02-17').lunar, '正月')
})

test('倒计时区分假期中、即将放假和没有安排', () => {
  const holidays = buildHolidayMap(2026, holidayRangesByYear[2026])
  assert.equal(getCountdown(parseDate('2026-09-19'), holidays).days, 6)
  assert.equal(getCountdown(parseDate('2026-09-25'), holidays).days, 0)
  assert.equal(getCountdown(parseDate('2026-12-31'), holidays), null)
  assert.equal(getCountdown(parseDate('2027-01-01'), {}), null)
})

test('倒计时按自然日计算，跨夏令时仍是一天', () => {
  const oldTimezone = process.env.TZ
  process.env.TZ = 'America/New_York'
  try {
    const holidays = buildHolidayMap(2026, [
      { key: 'national-day', name: '测试假期', startDate: '2026-11-02', endDate: '2026-11-02' },
    ])
    assert.equal(getCountdown(parseDate('2026-11-01'), holidays).days, 1)
  } finally {
    if (oldTimezone === undefined) delete process.env.TZ
    else process.env.TZ = oldTimezone
  }
})

test('当天中午仍属于假期，跨午夜后按新日期重新计算', () => {
  const holidays = buildHolidayMap(2026, holidayRangesByYear[2026])
  assert.equal(getCountdown(new Date(2026, 8, 24, 23, 59), holidays).days, 1)
  assert.equal(getCountdown(new Date(2026, 8, 25, 12, 30), holidays).days, 0)
  assert.equal(getCountdown(new Date(2026, 8, 28, 0, 0), holidays).days, 3)
})

test('年底倒计时使用下一年的已公布假期', () => {
  const holidays = buildCalendarHolidayMap(2025, holidayRangesByYear)
  assert.deepEqual(getCountdown(new Date(2025, 11, 31, 18), holidays), { name: '2026年元旦', days: 1 })
})

test('倒计时按日期选择最近的假期，跨年假期采用安排所属年份', () => {
  const holidays = buildHolidayMap(2024, [
    { key: 'spring-festival', name: '春节', startDate: '2024-02-10', endDate: '2024-02-17' },
    { key: 'new-year', name: '元旦', startDate: '2023-12-30', endDate: '2024-01-01' },
  ])
  assert.deepEqual(getCountdown(parseDate('2023-12-29'), holidays), { name: '2024年元旦', days: 1 })
  assert.deepEqual(getCountdown(parseDate('2023-12-31'), holidays), { name: '2024年元旦', days: 0 })
})

test('国庆和中秋合并使用简称时两个入口都能跳转', () => {
  const ranges = [{ key: 'mid-autumn', name: '国庆、中秋', startDate: '2025-10-01', endDate: '2025-10-08' }]
  assert.equal(getHolidayRange('national-day', ranges), ranges[0])
  assert.equal(getHolidayRange('mid-autumn', ranges), ranges[0])
})

test('远程年度安排同时驱动休班标记、假期跳转和倒计时', () => {
  const ranges = [{ key: 'national-day', name: '国庆节、中秋节', startDate: '2030-10-01', endDate: '2030-10-03', workdays: ['2030-09-29'] }]
  const map = buildHolidayMap(2030, ranges)
  assert.equal(map['2030-09-29'].badge, 'work')
  assert.equal(map['2030-10-02'].badge, 'rest')
  assert.equal(getHolidayRange('national-day', ranges).startDate, '2030-10-01')
  assert.equal(getHolidayRange('mid-autumn', ranges).startDate, '2030-10-01')
  assert.equal(getCountdown(parseDate('2030-09-28'), map).days, 3)
})
