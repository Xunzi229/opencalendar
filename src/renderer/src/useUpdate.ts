import { useEffect, useState } from 'react'
import { version } from '../../../package.json'
import { desktopApi } from './api/desktop'
import { formatDate } from './calendar'
import { checkUpdate, newVersion, readUpdate, updateKey } from './updates'

export function useUpdate(automaticDate?: string) {
  const [result, setResult] = useState(readUpdate)
  useEffect(() => {
    const refresh = (event: StorageEvent) => {
      if (event.key === updateKey || event.key === null) setResult(readUpdate())
    }
    window.addEventListener('storage', refresh)
    if (automaticDate) void checkUpdate(automaticDate, false, desktopApi.latestReleaseTag).then(setResult)
    return () => window.removeEventListener('storage', refresh)
  }, [automaticDate])

  async function checkNow() {
    setResult(await checkUpdate(formatDate(new Date()), true, desktopApi.latestReleaseTag))
  }
  return { result, checkNow, available: newVersion(version, result.latest) }
}
