import type { SubscriptionEvent, parseHolidayCalendar } from './ical'
import type { CalendarDay } from './calendar'

export const subscriptionKey = 'calendar.subscriptions.v1'
export const subscriptionColors = [
  { name: '珊瑚红', value: '#e14955' },
  { name: '湖蓝', value: '#1675dc' },
  { name: '松绿', value: '#008873' },
  { name: '紫罗兰', value: '#8656cd' },
  { name: '琥珀橙', value: '#c46b0a' },
]

export const appleCalendars = [
  ['hk_zh', '中国香港'],
  ['tw_zh', '中国台湾'],
  ['jp_ja', '日本'],
  ['us_en', '美国'],
].map(([id, region], index) => ({
  url: `https://calendars.icloud.com/holidays/${id}.ics`,
  name: `${region}节假日`,
  // 保留其余地区原有的预设颜色。
  color: subscriptionColors[index + 1].value,
}))

export interface Subscription {
  url: string
  name: string
  color: string
  enabled: boolean
  events: SubscriptionEvent[]
  checkedAt: number
  updatedAt: number
  error?: string
}

type StoragePort = Pick<Storage, 'getItem' | 'setItem'>
type Download = (url: string) => Promise<ReturnType<typeof parseHolidayCalendar>>
type Options = Pick<Subscription, 'url' | 'name' | 'color'>

export function normalizeSubscriptionUrl(input: string): string {
  const value = input.trim().replace(/^webcal:\/\//i, 'https://')
  let url: URL
  try {
    url = new URL(value)
    if (!/^https:\/\//i.test(value)) throw new Error()
  } catch {
    throw new Error('请输入 https:// 或 webcal:// 开头的订阅地址')
  }
  if (url.username || url.password) throw new Error('订阅地址不能包含账号或密码')
  url.hash = ''
  return url.href
}

function isStoredSubscription(item: Subscription): boolean {
  try {
    if (typeof item?.url !== 'string' || normalizeSubscriptionUrl(item.url) !== item.url) return false
  } catch {
    return false
  }
  return (
    typeof item.name === 'string' && typeof item.enabled === 'boolean' &&
    subscriptionColors.some(({ value }) => value === item.color) &&
    Number.isFinite(item.checkedAt) && Number.isFinite(item.updatedAt) &&
    (item.error === undefined || typeof item.error === 'string') &&
    Array.isArray(item.events) && item.events.every((event) =>
      typeof event?.title === 'string' &&
      typeof event.startDate === 'string' && typeof event.endDate === 'string',
    )
  )
}

function parseSubscriptions(raw: string | null): Subscription[] {
  try {
    const items = JSON.parse(raw ?? '[]')
    return items.filter(isStoredSubscription)
  } catch {
    return []
  }
}

export function createSubscriptions(
  storage: StoragePort,
  download: Download,
  now = Date.now,
) {
  let cached: string | null = null
  let items: Subscription[] = []
  const listeners = new Set<() => void>()
  const pending = new Map<string, Promise<void>>()
  reload()

  function reload() {
    try {
      const raw = storage.getItem(subscriptionKey)
      if (raw === cached) return
      cached = raw
      publish(parseSubscriptions(raw))
    } catch {
      // 存储暂时不可读时保留当前窗口已有的日历。
    }
  }

  function publish(next: Subscription[]) {
    items = next
    listeners.forEach((notify) => notify())
  }

  function save(next: Subscription[]) {
    try {
      const raw = JSON.stringify(next)
      storage.setItem(subscriptionKey, raw)
      cached = raw
    } catch {
      throw new Error('无法保存订阅，请检查本地存储空间')
    }
    publish(next)
  }

  function update(url: string, changes: Partial<Omit<Subscription, 'url'>>) {
    save(items.map((item) => item.url === url ? { ...item, ...changes } : item))
  }

  async function add(options: Options) {
    const url = normalizeSubscriptionUrl(options.url)
    if (items.some((item) => item.url === url)) throw new Error('已订阅这个日历')
    const { name, events } = await download(url)
    const updatedAt = now()
    save([...items, {
      url,
      name: options.name.trim() || name || new URL(url).hostname,
      color: options.color,
      enabled: true,
      events,
      checkedAt: updatedAt,
      updatedAt,
    }])
  }

  async function refresh(url: string) {
    const checkedAt = now()
    let result
    try {
      result = await download(url)
    } catch (error) {
      const message = error instanceof Error ? error.message : '更新失败'
      update(url, { checkedAt, error: message })
      throw new Error(message)
    }
    update(url, { events: result.events, checkedAt, updatedAt: now(), error: undefined })
  }

  function sync(url: string) {
    const current = pending.get(url)
    if (current) return current
    const request = refresh(url).finally(() => pending.delete(url))
    pending.set(url, request)
    return request
  }

  return {
    read: () => items,
    reload,
    subscribe(notify: () => void) {
      listeners.add(notify)
      return () => listeners.delete(notify)
    },
    add,
    update,
    remove: (url: string) => save(items.filter((item) => item.url !== url)),
    sync,
    check() {
      const today = new Date(now()).toDateString()
      const due = items.filter((item) =>
        item.enabled && new Date(item.checkedAt).toDateString() !== today,
      )
      return Promise.allSettled(due.map((item) => sync(item.url)))
    },
  }
}

export function subscriptionGroups(items: Subscription[], from: string, through = from) {
  return items.filter((item) => item.enabled)
    .map(({ url, name, color, events }) => ({
      url, name, color,
      events: events.filter((event) => event.startDate <= through && event.endDate >= from),
    }))
    .filter(({ events }) => events.length > 0)
}

export function subscriptionMonth(items: Subscription[], days: CalendarDay[]) {
  const visible = subscriptionGroups(items, days[0].key, days[days.length - 1].key)
    .flatMap(({ name, color, events }) => events.map((event) => ({ ...event, name, color })))
    .sort((a, b) => a.startDate.localeCompare(b.startDate))
  const current = days.filter((day) => day.isCurrentMonth)
  const start = current[0].key
  const end = current[current.length - 1].key
  const month = visible
    .filter((event) => event.startDate <= end && event.endDate >= start)
    .map((event) => ({ ...event, jumpDate: event.startDate < start ? start : event.startDate }))
  const byDate = new Map<string, typeof visible>()
  if (visible.length) {
    for (const { key } of days) {
      const events = visible.filter(({ startDate, endDate }) => startDate <= key && endDate >= key)
      if (events.length) byDate.set(key, events)
    }
  }
  return { month, byDate }
}
