import ICAL from 'ical.js'

export interface SubscriptionEvent {
  title: string
  startDate: string
  endDate: string
}

export function parseHolidayCalendar(
  raw: string,
  year = new Date().getFullYear(),
) {
  let name: string
  let events: SubscriptionEvent[]
  try {
    // 部分订阅直接写八位日期，ical.js 默认会把缺少 VALUE=DATE 的值当成时间。
    const input = raw.trim().replace(
      /^(DTSTART|DTEND|RECURRENCE-ID|EXDATE|RDATE):(\d{8}(?:,\d{8})*)$/gim,
      '$1;VALUE=DATE:$2',
    )
    // ical.js 仅取 VALUE=DATE 的前八位，避免误把带时间的条目当成全天节日。
    if (/^(?:DTSTART|DTEND);VALUE=DATE:\d{8}./im.test(input)) throw new Error()
    const calendar = new ICAL.Component(ICAL.parse(input))
    if (calendar.name !== 'vcalendar') throw new Error()
    name = String(
      calendar.getFirstPropertyValue('x-wr-calname')
      ?? calendar.getFirstPropertyValue('name')
      ?? '',
    ).trim()
    events = expandHolidays(calendar.getAllSubcomponents('vevent'), year + 10)
  } catch {
    throw new Error('无法解析节假日日历，请检查订阅地址和 iCalendar 格式')
  }
  if (!events.length) throw new Error('日历中没有可订阅的全天节日')
  return { name, events }
}

function expandHolidays(components: ICAL.Component[], lastYear: number) {
  const events = new Map<string, SubscriptionEvent>()
  const exceptions = new Set<string>()
  for (const component of components) {
    const recurrence = component.getFirstPropertyValue('recurrence-id')
    if (recurrence) {
      exceptions.add(`${component.getFirstPropertyValue('uid')}:${recurrence}`)
    }
  }

  let remaining = 10000
  for (const component of components) {
    if (String(component.getFirstPropertyValue('status')).toUpperCase() === 'CANCELLED') continue
    if (component.getFirstProperty('dtstart')?.type !== 'date') continue

    // 只应用同一 UID 的例外；默认的 Event 会收集父日历下所有例外。
    const event = new ICAL.Event(component, { exceptions: [] })
    const title = event.summary?.trim()
    if (!title) continue
    const days = holidayLength(event)
    const excluded = new Set(
      component.getAllProperties('exdate')
        .flatMap((property) => property.getValues().map(String)),
    )
    for (const date of holidayDates(event, lastYear)) {
      if (--remaining < 0) throw new Error()
      const startDate = date.toString()
      if (excluded.has(startDate)) continue
      if (!event.isRecurrenceException() && exceptions.has(`${event.uid}:${startDate}`)) {
        continue
      }
      // RFC 5545 全天事件的 DTEND 不含当天，月历区间两端都包含。
      const endDate = date.clone().adjust(days - 1, 0, 0, 0).toString()
      events.set(`${startDate}:${endDate}:${title}`, { title, startDate, endDate })
    }
  }
  return [...events.values()].sort((a, b) => a.startDate.localeCompare(b.startDate))
}

function holidayLength(event: ICAL.Event): number {
  for (const property of event.component.getAllProperties()) {
    if (property.type !== 'date') continue
    // ICAL.Time 会把 2 月 30 日自动进位到 3 月，需与原始日期对照。
    const dates = property.toJSON().slice(3)
    if (property.getValues().some((date, i) => date.toString() !== dates[i])) {
      throw new Error()
    }
  }
  const days = event.duration.toSeconds() / 86400
  if (!Number.isInteger(days) || days < 1 || days > 366) throw new Error()
  return days
}

function* holidayDates(event: ICAL.Event, lastYear: number): Generator<ICAL.Time> {
  const start = event.startDate
  yield start
  for (const property of event.component.getAllProperties('rdate')) {
    if (property.type === 'date') yield* property.getValues()
  }
  for (const property of event.component.getAllProperties('rrule')) {
    const rule = property.getFirstValue()
    if (!(rule instanceof ICAL.Recur)) throw new Error()
    const parts = Object.keys(rule.parts)
    if (rule.freq === 'YEARLY') {
      // 显式指定月中日期，避免 ical.js 把平年的 2 月 29 日进位到 3 月。
      if (parts.every((key) => key === 'BYMONTH')) rule.parts.BYMONTHDAY = [start.day]
    } else if (parts.length || !['MONTHLY', 'WEEKLY', 'DAILY'].includes(rule.freq)) {
      throw new Error()
    } else if (rule.interval > (lastYear - start.year + 1) * 366) {
      // ical.js 逐日累加间隔，超出展示范围的下一次无需计算。
      continue
    }
    // 迭代器初始化时就会搜索首个匹配日期，须提前限制无解的年度规则。
    if (!rule.until || rule.until.year > lastYear) {
      rule.until = ICAL.Time.fromDateString(`${lastYear}-12-31`)
    }
    const iterator = rule.iterator(start)
    for (let date = iterator.next(); date; date = iterator.next()) {
      yield date
    }
  }
}
