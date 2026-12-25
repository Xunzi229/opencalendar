import type { WeekStart } from './calendar'

export type TrayStyle = 'original' | 'day' | 'monthDay' | 'weekday'

export interface CalendarPreferences {
  windowBackground: string
  timeZone: string
  holidaysEnabled: boolean
  removedAppleCalendarUrls: string[]
  autoCheckUpdates: boolean
  weekStart: WeekStart
  showLunar: boolean
  showBadges: boolean
  showAlmanac: boolean
  almanacSource: 'local' | 'tianapi'
  trayStyle: TrayStyle
  trayFormat: string
  trayClock: boolean
  trayClockFormat: string
  trayBackground: string
  trayForeground: string
}

export const preferencesKey = 'calendar.appearance.v1'
export const defaultPreferences: CalendarPreferences = {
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

function parseColor(value: unknown): string {
  return typeof value === 'string' && /^#[0-9a-f]{6}$/i.test(value) ? value : ''
}

function parseTimeZone(value: unknown): string {
  if (typeof value !== 'string' || !value) return ''
  try {
    new Intl.DateTimeFormat('en', { timeZone: value })
    return value
  } catch {
    return ''
  }
}

export function parsePreferences(raw: string | null): CalendarPreferences {
  try {
    const value: unknown = JSON.parse(raw ?? 'null')
    if (!value || typeof value !== 'object') return { ...defaultPreferences }
    const record = value as Record<string, unknown>
    const { removedAppleCalendarUrls, trayStyle, trayFormat, trayClockFormat } = record
    return {
      windowBackground: record.windowBackground === 'glass'
        ? 'glass' : parseColor(record.windowBackground) || defaultPreferences.windowBackground,
      timeZone: parseTimeZone(record.timeZone),
      holidaysEnabled: record.holidaysEnabled !== false,
      removedAppleCalendarUrls: Array.isArray(removedAppleCalendarUrls) &&
        removedAppleCalendarUrls.every(url => typeof url === 'string')
        ? removedAppleCalendarUrls : [],
      autoCheckUpdates: record.autoCheckUpdates !== false,
      weekStart: record.weekStart === 'monday' ? 'monday' : 'sunday',
      showLunar:
        typeof record.showLunar === 'boolean' ? record.showLunar : true,
      showBadges:
        typeof record.showBadges === 'boolean' ? record.showBadges : true,
      showAlmanac: record.showAlmanac !== false,
      almanacSource: record.almanacSource === 'tianapi' ? 'tianapi' : 'local',
      trayStyle: trayStyle === 'day' || trayStyle === 'monthDay' || trayStyle === 'weekday'
        ? trayStyle : 'original',
      trayFormat: typeof trayFormat === 'string' && trayFormat.length <= 32 ? trayFormat : '',
      trayClock: record.trayClock === true,
      trayClockFormat: typeof trayClockFormat === 'string' && trayClockFormat.length <= 48 ? trayClockFormat : '',
      trayBackground: parseColor(record.trayBackground),
      trayForeground: parseColor(record.trayForeground),
    }
  } catch {
    return { ...defaultPreferences }
  }
}

export function readPreferences(): CalendarPreferences {
  try {
    return parsePreferences(window.localStorage.getItem(preferencesKey))
  } catch {
    return { ...defaultPreferences }
  }
}

export function savePreferences(patch: Partial<CalendarPreferences>): void {
  const next = { ...readPreferences(), ...patch }
  // Only notify views after the write succeeds, so a failed save never looks successful.
  window.localStorage.setItem(preferencesKey, JSON.stringify(next))
  window.dispatchEvent(new Event('calendar-preferences-changed'))
}
