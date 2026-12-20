import { listen } from '@tauri-apps/api/event'
import { invoke } from '@tauri-apps/api/core'
import { appleCalendars } from '../subscriptions'
import { githubReleaseTag } from '../updates'
import type {
  AlmanacRecord,
  AlmanacResult,
} from '../../../shared/almanac/types'
import type { ClockSnapshot } from '../../../shared/clock/types'

export interface DesktopApi {
  latestReleaseTag(): Promise<string>
  openUpdate(version: string, download: boolean): Promise<void>
  onTrayClock(listener: (text: string) => void): () => void
  setTrayImage(icon: string, tooltip: string): Promise<void>
  setTrayAppearance(icon: string | null, tooltip: string, clock: string | null, offsetMinutes?: number): Promise<void>
  fetchHolidayCalendar(url: string): Promise<string>
  openSettings(subscriptions: boolean): Promise<void>
  onShowSubscriptions(listener: () => void): () => void
  getAlmanac(date: string): Promise<AlmanacResult>
  getClockSnapshot(): Promise<ClockSnapshot>
  getApiKey(): Promise<string>
  setApiKey(value: string): Promise<void>
  isAutostartEnabled(): Promise<boolean>
  setAutostartEnabled(enabled: boolean): Promise<boolean>
  closeCurrentWindow(): Promise<void>
  reportCalendarSize(size: { width: number; height: number }): Promise<void>
  onClockChanged(listener: (snapshot: ClockSnapshot) => void): () => void
  onAlmanacUpdated(listener: (record: AlmanacRecord | null) => void): () => void
  onCalendarShown(listener: (snapshot: ClockSnapshot) => void): () => void
  onCalendarHidden(listener: () => void): () => void
}

const BROWSER_API_KEY = 'calendar.tianApiKey'
const MAX_CALENDAR_BYTES = 2 * 1024 * 1024

export const supportsTrayAppearance = !navigator.userAgent.includes('Windows')

export function isTauriRuntime(): boolean {
  if (typeof window === 'undefined') {
    return false
  }

  const runtimeWindow = window as typeof window & {
    __TAURI_INTERNALS__?: unknown
  }

  return typeof runtimeWindow.__TAURI_INTERNALS__ !== 'undefined'
}

function createClockSnapshot(): ClockSnapshot {
  const now = new Date()

  return {
    iso: now.toISOString(),
    dateKey: `${now.getFullYear()}-${String(now.getMonth() + 1).padStart(2, '0')}-${String(now.getDate()).padStart(2, '0')}`,
    timezoneOffset: now.getTimezoneOffset(),
    timeZone: Intl.DateTimeFormat().resolvedOptions().timeZone || '',
  }
}

function subscribe<T>(
  eventName: string,
  listener: (payload: T) => void,
): () => void {
  if (!isTauriRuntime()) {
    return () => {}
  }

  let active = true
  const unlisten = listen<T>(eventName, (event) => {
    if (active) {
      listener(event.payload)
    }
  })

  return () => {
    active = false
    void unlisten.then((dispose) => {
      dispose()
    })
  }
}

const browserDesktopApi: DesktopApi = {
  latestReleaseTag: githubReleaseTag,
  async openUpdate(version) {
    window.open(`https://github.com/Xunzi229/opencalendar/releases/tag/v${version}`, '_blank', 'noopener')
  },
  onTrayClock() { return () => {} },
  async setTrayImage() {},
  async setTrayAppearance() {},
  async openSettings(subscriptions) {
    window.location.assign(subscriptions ? './?view=settings&page=subscriptions' : './?view=settings')
  },
  onShowSubscriptions() {
    return () => {}
  },
  async fetchHolidayCalendar(url) {
    if (import.meta.env.DEV && appleCalendars.some((item) => item.url === url)) {
      url = new URL(url).pathname
    }
    const signal = AbortSignal.timeout(15000)
    const failed = () => {
      throw new Error(signal.aborted
        ? '读取订阅超时，请稍后重试'
        : '无法读取订阅，请检查地址或网络。跨域受限时请使用桌面端。')
    }
    const response = await fetch(url, {
      signal,
      credentials: 'omit',
      referrerPolicy: 'no-referrer',
      redirect: 'error',
      cache: 'no-store',
    }).catch(failed)
    if (!response.ok) throw new Error(`订阅源返回 HTTP ${response.status}`)
    if (!response.body) throw new Error('订阅文件为空')
    const reader = response.body.getReader()
    const chunks: Uint8Array<ArrayBuffer>[] = []
    let size = 0
    while (true) {
      const { done, value } = await reader.read().catch(failed)
      if (done) break
      size += value.byteLength
      if (size > MAX_CALENDAR_BYTES) {
        void reader.cancel()
        throw new Error('订阅文件超过 2 MiB')
      }
      chunks.push(value)
    }
    const bytes = await new Blob(chunks).arrayBuffer()
    try {
      return new TextDecoder('utf-8', { fatal: true }).decode(bytes)
    } catch {
      throw new Error('订阅文件需要使用 UTF-8 编码')
    }
  },
  async getAlmanac(): Promise<AlmanacResult> {
    return {
      record: null,
      source: 'none',
    }
  },
  async getClockSnapshot(): Promise<ClockSnapshot> {
    return createClockSnapshot()
  },
  async getApiKey(): Promise<string> {
    return window.localStorage.getItem(BROWSER_API_KEY) ?? ''
  },
  async setApiKey(value: string): Promise<void> {
    const nextValue = value.trim()

    if (nextValue) {
      window.localStorage.setItem(BROWSER_API_KEY, nextValue)
    } else {
      window.localStorage.removeItem(BROWSER_API_KEY)
    }
  },
  async closeCurrentWindow(): Promise<void> {},
  async isAutostartEnabled(): Promise<boolean> {
    throw new Error('浏览器预览不支持开机自动启动')
  },
  async setAutostartEnabled(): Promise<boolean> {
    throw new Error('浏览器预览不支持开机自动启动')
  },
  async reportCalendarSize(): Promise<void> {},
  onClockChanged(listener) {
    const refresh = () => {
      if (document.visibilityState === 'visible') listener(createClockSnapshot())
    }
    const timer = window.setInterval(refresh, 30000)
    document.addEventListener('visibilitychange', refresh)
    return () => {
      window.clearInterval(timer)
      document.removeEventListener('visibilitychange', refresh)
    }
  },
  onAlmanacUpdated(): () => void {
    return () => {}
  },
  onCalendarShown(): () => void {
    return () => {}
  },
  onCalendarHidden(): () => void {
    return () => {}
  },
}

function trayPng(icon: string): number[] {
  return Array.from(atob(icon.split(',')[1]), char => char.charCodeAt(0))
}

const tauriDesktopApi: DesktopApi = {
  latestReleaseTag() {
    return invoke<string>('latest_release_tag').catch(githubReleaseTag)
  },
  openUpdate(version, download) {
    return invoke('open_update', { version, download })
  },
  onTrayClock(listener) {
    return subscribe<string>('tray-clock', listener)
  },
  setTrayImage(icon, tooltip) {
    return invoke('set_tray_image', { png: trayPng(icon), tooltip })
  },
  setTrayAppearance(icon, tooltip, clock, offsetMinutes) {
    const png = icon ? trayPng(icon) : null
    return invoke('set_tray_appearance', { png, tooltip, clock, offsetMinutes: offsetMinutes ?? null })
  },
  openSettings(subscriptions) {
    return invoke('open_settings', { subscriptions })
  },
  onShowSubscriptions(listener) {
    return subscribe<void>('show-subscriptions', listener)
  },
  async fetchHolidayCalendar(url) {
    return invoke<string>('fetch_holiday_calendar', { url }).catch((message) => {
      throw new Error(message)
    })
  },
  getAlmanac(date) {
    return invoke<AlmanacResult>('get_almanac', { date })
  },
  getClockSnapshot() {
    return invoke<ClockSnapshot>('get_clock_snapshot')
  },
  getApiKey() {
    return invoke<string>('get_api_key')
  },
  setApiKey(value) {
    return invoke('set_api_key', { value })
  },
  closeCurrentWindow() {
    return invoke('close_current_window')
  },
  isAutostartEnabled() {
    return invoke<boolean>('is_autostart_enabled')
  },
  setAutostartEnabled(enabled) {
    return invoke<boolean>('set_autostart_enabled', { enabled })
  },
  reportCalendarSize(size) {
    return invoke('report_calendar_size', size)
  },
  onClockChanged(listener) {
    return subscribe<ClockSnapshot>('clock-changed', listener)
  },
  onAlmanacUpdated(listener) {
    return subscribe<AlmanacRecord | null>('almanac-updated', listener)
  },
  onCalendarShown(listener) {
    return subscribe<ClockSnapshot>('calendar-shown', listener)
  },
  onCalendarHidden(listener) {
    return subscribe<void>('calendar-hidden', listener)
  },
}

export const desktopApi: DesktopApi = isTauriRuntime()
  ? tauriDesktopApi
  : browserDesktopApi
