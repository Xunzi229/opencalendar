type DayKind = 'normal' | 'holiday' | 'workday' | 'muted'
type BadgeKind = 'rest' | 'work'
type WeekStart = 'sunday' | 'monday'
type HolidayKey =
  | 'all'
  | 'new-year'
  | 'spring-festival'
  | 'qingming'
  | 'labor-day'
  | 'dragon-boat'
  | 'mid-autumn'
  | 'national-day'

interface CalendarView {
  todayKey: string
  selectedDateKey: string
  viewYear: number
  viewMonth: number
}

interface CalendarDay {
  date: Date
  day: number
  key: string
  lunar: string
  kind: DayKind
  badge?: BadgeKind
  isCurrentMonth: boolean
  isToday: boolean
}

interface HolidayInfo {
  year: number
  holidayKey?: HolidayKey
  name: string
  kind: Exclude<DayKind, 'normal' | 'muted'>
  badge: BadgeKind
}

interface HolidayOption {
  key: HolidayKey
  label: string
}

interface HolidayRange {
  key: Exclude<HolidayKey, 'all'>
  name: string
  startDate: string
  endDate: string
  workdays?: string[]
  sourceUrl?: string
}

const text = {
  allHolidays: '\u5047\u671f',
  year: '\u5e74',
  month: '\u6708',
  today: '\u4eca\u5929',
  previousMonth: '\u4e0a\u4e2a\u6708',
  nextMonth: '\u4e0b\u4e2a\u6708',
  rest: '\u4f11',
  work: '\u73ed',
  suitable: '\u5b9c',
  avoid: '\u5fcc',
  distance: '\u8ddd\u79bb',
  remains: '\u8fd8\u6709',
  days: '\u5929',
  nextHoliday: '\u4e0b\u4e00\u4e2a\u8282\u65e5',
  noHolidayData:
    '\u5f53\u524d\u5e74\u4efd\u6682\u65e0\u8be5\u8282\u5047\u65e5\u6570\u636e',
  zodiacHorse: '\u9a6c',
  settingsTitle: '\u8bbe\u7f6e',
  apiKeyLabel: 'TianAPI Key',
  save: '\u4fdd\u5b58',
  clear: '\u6e05\u9664',
  close: '\u5173\u95ed',
  apiKeySaved: 'TianAPI Key \u5df2\u4fdd\u5b58',
  apiKeyCleared: 'TianAPI Key \u5df2\u6e05\u9664',
  apiKeyHint:
    '\u672a\u914d\u7f6e\u6216 Key \u5931\u6548\u65f6\uff0c\u9ec4\u5386\u9762\u677f\u4f1a\u81ea\u52a8\u9690\u85cf\u3002',
}

const sundayFirst = ['日', '一', '二', '三', '四', '五', '六']
const mondayFirst = [...sundayFirst.slice(1), sundayFirst[0]]
const monthOptions = Array.from({ length: 12 }, (_, index) => index + 1)

const holidayOptions: HolidayOption[] = [
  { key: 'all', label: text.allHolidays },
  { key: 'new-year', label: '\u5143\u65e6' },
  { key: 'spring-festival', label: '\u6625\u8282' },
  { key: 'qingming', label: '\u6e05\u660e\u8282' },
  { key: 'labor-day', label: '\u52b3\u52a8\u8282' },
  { key: 'dragon-boat', label: '\u7aef\u5348\u8282' },
  { key: 'mid-autumn', label: '\u4e2d\u79cb\u8282' },
  { key: 'national-day', label: '\u56fd\u5e86\u8282' },
]

const festivalMap: Record<string, string> = {
  '01-01': '\u5143\u65e6',
  '02-14': '\u60c5\u4eba\u8282',
  '03-08': '\u5987\u5973\u8282',
  '03-12': '\u690d\u6811\u8282',
  '04-01': '\u611a\u4eba\u8282',
  '04-22': '\u5730\u7403\u65e5',
  '05-01': '\u52b3\u52a8\u8282',
  '05-04': '\u9752\u5e74\u8282',
  '06-01': '\u513f\u7ae5\u8282',
  '09-10': '\u6559\u5e08\u8282',
  '10-01': '\u56fd\u5e86\u8282',
  '12-25': '\u5723\u8bde\u8282',
}

const lunarDayNames = [
  '\u521d\u4e00',
  '\u521d\u4e8c',
  '\u521d\u4e09',
  '\u521d\u56db',
  '\u521d\u4e94',
  '\u521d\u516d',
  '\u521d\u4e03',
  '\u521d\u516b',
  '\u521d\u4e5d',
  '\u521d\u5341',
  '\u5341\u4e00',
  '\u5341\u4e8c',
  '\u5341\u4e09',
  '\u5341\u56db',
  '\u5341\u4e94',
  '\u5341\u516d',
  '\u5341\u4e03',
  '\u5341\u516b',
  '\u5341\u4e5d',
  '\u4e8c\u5341',
  '\u5eff\u4e00',
  '\u5eff\u4e8c',
  '\u5eff\u4e09',
  '\u5eff\u56db',
  '\u5eff\u4e94',
  '\u5eff\u516d',
  '\u5eff\u4e03',
  '\u5eff\u516b',
  '\u5eff\u4e5d',
  '\u4e09\u5341',
  '\u521d\u4e00',
]

const lunarFormatter = new Intl.DateTimeFormat('zh-CN-u-ca-chinese', {
  timeZone: 'UTC',
  month: 'long',
  day: 'numeric',
})

function getLunarDate(date: Date): {
  month: string
  day: string
  label: string
} {
  // Intl 会保留创建时的时区，按本地年月日构造 UTC 日期可避免切换时区后错日。
  const parts = lunarFormatter.formatToParts(
    Date.UTC(date.getFullYear(), date.getMonth(), date.getDate()),
  )
  const month = parts.find((part) => part.type === 'month')?.value ?? ''
  const dayNumber = Number(parts.find((part) => part.type === 'day')?.value)
  const day = lunarDayNames[dayNumber - 1] ?? ''
  return { month, day, label: dayNumber === 1 ? month : day }
}

function classNames(...names: Array<string | false | undefined>): string {
  return names.filter(Boolean).join(' ')
}

function formatDate(date: Date): string {
  const year = date.getFullYear()
  const month = String(date.getMonth() + 1).padStart(2, '0')
  const day = String(date.getDate()).padStart(2, '0')

  return `${year}-${month}-${day}`
}

export function calendarClock(instant: Date, timeZone: string) {
  if (!timeZone) return { dateKey: formatDate(instant), offsetMinutes: undefined }
  const parts = new Intl.DateTimeFormat('en-US', {
    timeZone, year: 'numeric', month: '2-digit', day: '2-digit',
    hour: '2-digit', minute: '2-digit', hourCycle: 'h23',
  }).formatToParts(instant)
  const { year, month, day, hour, minute } = Object.fromEntries(
    parts.map(({ type, value }) => [type, value]),
  )
  const dateKey = `${year}-${month}-${day}`
  // 用同一时刻的当地年月日和时分求偏移，保留夏令时及半小时、四分之一小时时区。
  const wallMinutes = Date.parse(`${dateKey}T${hour}:${minute}:00Z`) / 60_000
  return { dateKey, offsetMinutes: wallMinutes - Math.floor(instant.getTime() / 60_000) }
}

function parseDate(date: string): Date {
  const [year, month, day] = date.split('-').map(Number)

  return new Date(year, month - 1, day)
}

function formatHolidayRange(start: string, end: string): string {
  const [year, month, day] = start.split('-').map(Number)
  const [lastYear, lastMonth, lastDay] = end.split('-').map(Number)
  if (year !== lastYear) return `${start} 至 ${end}`
  const first = `${month}月${day}日`
  if (start === end) return first
  const nextMonth = month === lastMonth ? '' : `${lastMonth}月`
  return `${first}至${nextMonth}${lastDay}日`
}

function calendarForDate(
  todayKey: string,
  selectedDateKey = todayKey,
): CalendarView {
  const date = parseDate(selectedDateKey)
  return {
    todayKey,
    selectedDateKey,
    viewYear: date.getFullYear(),
    viewMonth: date.getMonth() + 1,
  }
}

function syncCalendarDate(view: CalendarView, todayKey: string): CalendarView {
  if (todayKey === view.todayKey) return view
  if (view.selectedDateKey !== view.todayKey) return { ...view, todayKey }

  // 选中日跟随今天时，用户仍可能在浏览其他月份。
  const previous = parseDate(view.todayKey)
  if (
    view.viewYear !== previous.getFullYear() ||
    view.viewMonth !== previous.getMonth() + 1
  ) {
    return { ...view, todayKey, selectedDateKey: todayKey }
  }
  return calendarForDate(todayKey)
}

function weekDaysFor(weekStart: WeekStart = 'sunday'): string[] {
  return weekStart === 'monday' ? mondayFirst : sundayFirst
}

function addMonths(
  year: number,
  month: number,
  delta: number,
): { year: number; month: number } {
  const date = new Date(year, month - 1 + delta, 1)

  return {
    year: date.getFullYear(),
    month: date.getMonth() + 1,
  }
}

function eachDate(startDate: string, endDate: string): string[] {
  const dates: string[] = []
  const cursor = parseDate(startDate)
  const end = parseDate(endDate)

  while (cursor <= end) {
    dates.push(formatDate(cursor))
    cursor.setDate(cursor.getDate() + 1)
  }

  return dates
}

function buildHolidayMap(
  year: number,
  ranges: HolidayRange[] = [],
): Record<string, HolidayInfo> {
  const result: Record<string, HolidayInfo> = {}

  for (const range of ranges) {
    for (const date of eachDate(range.startDate, range.endDate)) {
      result[date] = {
        year,
        holidayKey: range.key,
        name: range.name,
        kind: 'holiday',
        badge: 'rest',
      }
    }

    for (const date of range.workdays ?? []) {
      result[date] = {
        year,
        holidayKey: range.key,
        name: '\u8865\u73ed',
        kind: 'workday',
        badge: 'work',
      }
    }
  }

  return result
}

function buildCalendarHolidayMap(
  year: number,
  years: Record<number, HolidayRange[]>,
) {
  // 月历会显示相邻月份，元旦假期和补班也可能落在相邻年份。
  return {
    ...buildHolidayMap(year - 1, years[year - 1]),
    ...buildHolidayMap(year, years[year]),
    ...buildHolidayMap(year + 1, years[year + 1]),
  }
}

function getHolidayRange(
  key: HolidayKey,
  ranges: HolidayRange[] = [],
): HolidayRange | undefined {
  if (key === 'all') {
    return undefined
  }

  // 合并假期会使用“国庆、中秋”等简称。
  const label = holidayOptions.find((option) => option.key === key)!.label
  const name = label.length > 2 ? label.replace(/节$/, '') : label
  return ranges.find((range) => range.key === key || range.name.includes(name))
}

function getDisplayText(
  dateKey: string,
  schedule: HolidayInfo | undefined,
): string | undefined {
  return schedule?.name ?? festivalMap[dateKey.slice(-5)]
}

function buildMonthDays(
  year: number,
  month: number,
  holidayMap: Record<string, HolidayInfo>,
  today: Date,
  weekStart: WeekStart = 'sunday',
): CalendarDay[] {
  const weekday = new Date(year, month - 1, 1).getDay()
  const startOffset = weekStart === 'monday' ? (weekday + 6) % 7 : weekday
  const gridStart = new Date(year, month - 1, 1 - startOffset)
  const todayKey = formatDate(today)

  return Array.from({ length: 42 }, (_, index) => {
    const date = new Date(gridStart)
    date.setDate(gridStart.getDate() + index)

    const fullDate = formatDate(date)
    const info = holidayMap[fullDate]
    const isCurrentMonth = date.getMonth() === month - 1
    const kind: DayKind = !isCurrentMonth ? 'muted' : (info?.kind ?? 'normal')

    return {
      date,
      day: date.getDate(),
      key: fullDate,
      lunar: getDisplayText(fullDate, info) ?? getLunarDate(date).label,
      kind,
      badge: info?.badge,
      isCurrentMonth,
      isToday: fullDate === todayKey,
    }
  })
}

function getCountdown(
  baseDate: Date,
  holidayMap: Record<string, HolidayInfo>,
): { name: string; days: number } | null {
  const today = formatDate(baseDate)
  let next: string | undefined
  for (const date in holidayMap) {
    if (date < today || (next && date >= next)) continue
    if (holidayMap[date].kind === 'holiday') next = date
  }

  if (!next) {
    return null
  }

  const holiday = holidayMap[next]
  return {
    name: `${holiday.year}${text.year}${holiday.name}`,
    days: (Date.parse(next) - Date.parse(today)) / 86400000,
  }
}

function badgeText(badge: BadgeKind): string {
  return text[badge]
}

function buildYearWindow(start: number, end: number): number[] {
  return Array.from({ length: end - start + 1 }, (_, index) => start + index)
}

export type { CalendarDay, HolidayKey, HolidayRange, WeekStart }
export {
  text,
  weekDaysFor,
  monthOptions,
  holidayOptions,
  classNames,
  formatDate,
  formatHolidayRange,
  parseDate,
  calendarForDate,
  syncCalendarDate,
  addMonths,
  buildHolidayMap,
  buildCalendarHolidayMap,
  getHolidayRange,
  getDisplayText,
  buildMonthDays,
  getCountdown,
  badgeText,
  buildYearWindow,
  getLunarDate,
}
