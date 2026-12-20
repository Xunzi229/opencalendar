import { useEffect, useSyncExternalStore } from 'react'
import { desktopApi } from './api/desktop'
import { createSubscriptions, subscriptionKey } from './subscriptions'

export const subscriptions = createSubscriptions(
  {
    getItem: (key) => window.localStorage.getItem(key),
    setItem: (key, value) => window.localStorage.setItem(key, value),
  },
  async (url) => {
    const [raw, { parseHolidayCalendar }] = await Promise.all([
      desktopApi.fetchHolidayCalendar(url),
      import('./ical'),
    ])
    return parseHolidayCalendar(raw)
  },
)

export function useSubscriptions() {
  const items = useSyncExternalStore(subscriptions.subscribe, subscriptions.read)
  useEffect(() => {
    const reload = (event: StorageEvent) => {
      if (event.key === subscriptionKey || event.key === null) subscriptions.reload()
    }
    window.addEventListener('storage', reload)
    window.addEventListener('focus', subscriptions.reload)
    return () => {
      window.removeEventListener('storage', reload)
      window.removeEventListener('focus', subscriptions.reload)
    }
  }, [])
  return items
}
