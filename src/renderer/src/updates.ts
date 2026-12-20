export const updateKey = 'calendar.update'
const stableVersion = /^\d+\.\d+\.\d+$/

export interface UpdateCheck {
  date: string
  latest: string | null
  failed: boolean
}

export function readUpdate(): UpdateCheck {
  try {
    const cached = JSON.parse(localStorage.getItem(updateKey) ?? 'null')
    if (typeof cached?.date === 'string') {
      return {
        date: cached.date,
        latest: typeof cached.latest === 'string' && stableVersion.test(cached.latest) ? cached.latest : null,
        failed: cached.failed === true,
      }
    }
  } catch {
    // 存储不可用时仍可在本次会话中手动检查。
  }
  return { date: '', latest: null, failed: false }
}

export function newVersion(current: string, latest: string | null): string | null {
  if (!latest) return null
  const [base, preview] = current.split('-')
  const installed = base.split('.').map(Number)
  const available = latest.split('.').map(Number)
  for (let i = 0; i < 3; i++) {
    if (available[i] !== installed[i]) return available[i] > installed[i] ? latest : null
  }
  return preview ? latest : null
}

export async function githubReleaseTag(): Promise<string> {
  const response = await fetch('https://api.github.com/repos/Xunzi229/opencalendar/releases/latest', {
    signal: AbortSignal.timeout(10000),
    cache: 'no-store',
    credentials: 'omit',
    referrerPolicy: 'no-referrer',
  })
  if (!response.ok) throw new Error(String(response.status))
  const release = await response.json()
  if (release.draft || release.prerelease) throw new Error('不是正式版')
  return release.tag_name
}

export async function checkUpdate(date: string, manual: boolean, getTag = githubReleaseTag): Promise<UpdateCheck> {
  const previous = readUpdate()
  if (!manual && date === previous.date) return previous

  let result: UpdateCheck
  try {
    const tag = await getTag()
    const latest = tag.startsWith('v') ? tag.slice(1) : ''
    if (!stableVersion.test(latest)) throw new Error('无效的正式版信息')
    result = { date, latest, failed: false }
  } catch {
    result = { date, latest: previous.latest, failed: true }
  }
  try {
    localStorage.setItem(updateKey, JSON.stringify(result))
  } catch {
    // 仍向当前窗口返回网络检查结果。
  }
  return result
}
