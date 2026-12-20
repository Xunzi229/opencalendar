import { calendarClock } from './calendar'

const commonZones = new Map([
  ['', '跟随系统'],
  ['UTC', '协调世界时（UTC）'],
  ['Asia/Shanghai', '北京时间'],
  ['Asia/Hong_Kong', '香港'],
  ['Asia/Macau', '澳门'],
  ['Asia/Taipei', '台北'],
  ['Asia/Tokyo', '东京'],
  ['Asia/Seoul', '首尔'],
  ['Asia/Singapore', '新加坡'],
  ['Asia/Bangkok', '曼谷'],
  ['Asia/Kolkata', '新德里'],
  ['Asia/Dubai', '迪拜'],
  ['Europe/London', '伦敦'],
  ['Europe/Paris', '巴黎'],
  ['Europe/Berlin', '柏林'],
  ['America/New_York', '纽约'],
  ['America/Chicago', '芝加哥'],
  ['America/Denver', '丹佛'],
  ['America/Los_Angeles', '洛杉矶'],
  ['America/Toronto', '多伦多'],
  ['America/Vancouver', '温哥华'],
  ['Australia/Sydney', '悉尼'],
  ['Pacific/Auckland', '奥克兰'],
])
const zones = [...new Set([...commonZones.keys(), ...(Intl.supportedValuesOf?.('timeZone') ?? [])])]

export function timeZoneLabel(zone: string): string {
  return commonZones.get(zone) ?? zone
}

export function formatUtcOffset(minutes: number): string {
  const absolute = Math.abs(minutes)
  const hours = String(Math.floor(absolute / 60)).padStart(2, '0')
  const remainder = String(absolute % 60).padStart(2, '0')
  return `UTC${minutes < 0 ? '-' : '+'}${hours}:${remainder}`
}

export function timeZoneOptions(now: Date) {
  return zones.map(zone => ({
    zone,
    label: timeZoneLabel(zone),
    offset: formatUtcOffset(calendarClock(now, zone).offsetMinutes ?? -now.getTimezoneOffset()),
  }))
}

export function filterTimeZones(options: ReturnType<typeof timeZoneOptions>, query: string) {
  const term = query.toLowerCase().replace(/[\s_]/g, '')
  if (!term) return options
  const offset = /^(?:utc|gmt)?([+-])(\d{1,2})(?::(\d{0,2})|(\d{2}))?$/.exec(term)
  if (offset) {
    const [, sign, hour, minute, compactMinute] = offset
    const prefix = `UTC${sign}${hour.padStart(2, '0')}:${minute ?? compactMinute ?? ''}`
    return options.filter(item => item.offset.startsWith(prefix))
  }
  return options.filter(({ zone, label }) => {
    const alias = zone === 'Asia/Shanghai' ? '上海' : ''
    return `${label}${alias}${zone}`.toLowerCase().replaceAll('_', '').includes(term)
  })
}
