import { useEffect, useLayoutEffect, useState } from 'react'
import { preferencesKey, readPreferences } from './preferences'
import { isDarkColor } from './trayDate'

export function useHolidayData(enabled: boolean) {
  const [data, setData] = useState<typeof import('./holidayData') | null>(null)
  useEffect(() => {
    if (enabled && !data) void import('./holidayData').then(setData)
  }, [enabled, data])
  return enabled ? data : null
}

function useDarkSurface(background: string) {
  const [dark, setDark] = useState(() => window.matchMedia('(prefers-color-scheme: dark)').matches)
  useEffect(() => {
    if (background) return
    const theme = window.matchMedia('(prefers-color-scheme: dark)')
    const refresh = () => setDark(theme.matches)
    refresh()
    theme.addEventListener('change', refresh)
    return () => theme.removeEventListener('change', refresh)
  }, [background])
  return background ? isDarkColor(background) : dark
}

export function useTrayForeground(background: string, foreground: string) {
  const dark = useDarkSurface(background)
  return foreground || (dark ? '#ffffff' : '#15161a')
}

export function usePreferences() {
  const [preferences, setPreferences] = useState(readPreferences)
  const color = preferences.windowBackground === 'glass' ? '' : preferences.windowBackground
  const dark = useDarkSurface(color)
  useLayoutEffect(() => {
    const root = document.documentElement
    root.dataset.scheme = dark ? 'dark' : 'light'
    root.style.setProperty('--window-color', color)
  }, [color, dark])

  useEffect(() => {
    const refresh = () => setPreferences(readPreferences())
    const onStorage = (event: StorageEvent) => {
      if (event.key === preferencesKey || event.key === null) refresh()
    }
    window.addEventListener('storage', onStorage)
    window.addEventListener('calendar-preferences-changed', refresh)
    window.addEventListener('focus', refresh)
    // Subscribe first, then reconcile changes made between render and subscription.
    refresh()
    return () => {
      window.removeEventListener('storage', onStorage)
      window.removeEventListener('calendar-preferences-changed', refresh)
      window.removeEventListener('focus', refresh)
    }
  }, [])
  return { ...preferences, dark }
}
