import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react'
import { desktopApi, isTauriRuntime, supportsTrayAppearance } from './api/desktop'
import { buildMonthDays, buildHolidayMap, classNames, text, weekDaysFor } from './calendar'
import { DayLabel } from './DayLabel'
import { savePreferences, type CalendarPreferences } from './preferences'
import { usePreferences } from './usePreferences'
import { SubscriptionSettings } from './SubscriptionSettings'
import { TrayAppearance } from './TrayAppearance'
import { version } from '../../../package.json'

type SettingsPage = 'appearance' | 'subscriptions' | 'almanac' | 'startup' | 'about'
const settingsPages: { id: SettingsPage; label: string; icon: string }[] = [
  { id: 'appearance', label: '个性化', icon: 'appearance' },
  { id: 'subscriptions', label: '节日订阅', icon: 'subscriptions' },
  { id: 'almanac', label: '黄历服务', icon: 'calendar' },
  { id: 'startup', label: '启动项', icon: 'power' },
  { id: 'about', label: '关于', icon: 'info' },
]

function SettingsIcon({ name }: { name: string }): React.ReactElement {
  return (
    <svg
      className={`settings-icon icon-${name}`}
      width="24"
      height="24"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      {name === 'appearance' ? (
        <>
          <path d="M12 3a9 9 0 1 0 0 18h1.5a2 2 0 0 0 1.5-3.3 1.5 1.5 0 0 1 1.2-2.5H18a3 3 0 0 0 3-3A9 9 0 0 0 12 3Z" />
          <path d="M7 10h.01M10 6h.01M15 6h.01M18 10h.01" />
        </>
      ) : name === 'subscriptions' ? (
        <>
          <rect x="3" y="5" width="18" height="16" rx="3" />
          <path d="M7 3v4m10-4v4M3 10h18m-9 3v5m-2.5-2.5h5" />
        </>
      ) : name === 'menu' ? (
        <path d="M4 6h16M4 12h16M4 18h16" />
      ) : name === 'power' ? (
        <>
          <path d="M12 3v8" />
          <path d="M6.4 5.8a9 9 0 1 0 11.2 0" />
        </>
      ) : name === 'info' ? (
        <>
          <circle cx="12" cy="12" r="9" />
          <path d="M12 11v6M12 7h.01" />
        </>
      ) : (
        <>
          <rect x="4" y="5" width="16" height="16" rx="3" />
          <path d="M8 3v4m8-4v4M4 10h16M8 14h2m4 0h2m-8 3h2" />
        </>
      )}
    </svg>
  )
}

export function SettingsApp(): React.ReactElement {
  const [page, setPage] = useState<SettingsPage>(() =>
    new URLSearchParams(window.location.search).get('page') === 'subscriptions'
      ? 'subscriptions'
      : 'appearance',
  )
  const [subscriptionBusy, setSubscriptionBusy] = useState(false)
  const preferences = usePreferences()
  const weekDays = weekDaysFor(preferences.weekStart)
  // 固定在春节前有补班的这一周，切换起始日后仍能预览休班标记。
  const preview = useMemo(() => {
    const days = buildMonthDays(2026, 2, buildHolidayMap(2026), new Date(2026, 1, 11), preferences.weekStart)
    const start = Math.floor(days.findIndex(day => day.isToday) / 7) * 7
    return days.slice(start, start + 7)
  }, [preferences.weekStart])
  const [preferenceMessage, setPreferenceMessage] = useState('')
  const [keyLoading, setKeyLoading] = useState(true)
  const [keyLoadFailed, setKeyLoadFailed] = useState(false)
  const [keyVisible, setKeyVisible] = useState(false)
  const [keyStatus, setKeyStatus] = useState<'success' | 'error'>('success')
  const [closeError, setCloseError] = useState('')
  const [apiKey, setApiKey] = useState('')
  const [message, setMessage] = useState('')
  const [busy, setBusy] = useState(false)
  const [autostartEnabled, setAutostartEnabled] = useState<boolean | null>(null)
  const [autostartLoading, setAutostartLoading] = useState(isTauriRuntime)
  const [autostartSaving, setAutostartSaving] = useState(false)
  const [autostartError, setAutostartError] = useState('')
  const autostartRequest = useRef(0)
  const savingAutostart = useRef(false)
  const desktopRuntime = isTauriRuntime()
  const preventClose = busy || autostartSaving || subscriptionBusy

  useEffect(() => desktopApi.onShowSubscriptions(() => {
    setKeyVisible(false)
    setPage('subscriptions')
  }), [])

  const refreshAutostart = useCallback(async (): Promise<void> => {
    if (!isTauriRuntime() || savingAutostart.current) return
    const request = ++autostartRequest.current
    setAutostartLoading(true)
    setAutostartError('')
    try {
      const enabled = await desktopApi.isAutostartEnabled()
      if (request === autostartRequest.current) setAutostartEnabled(enabled)
    } catch {
      if (request === autostartRequest.current) {
        setAutostartEnabled(null)
        setAutostartError('无法读取系统启动项，请重试')
      }
    } finally {
      if (request === autostartRequest.current) setAutostartLoading(false)
    }
  }, [])

  useEffect(() => {
    void refreshAutostart()
    const onFocus = (): void => {
      void refreshAutostart()
    }
    const onVisible = (): void => {
      if (document.visibilityState === 'visible') void refreshAutostart()
    }
    window.addEventListener('focus', onFocus)
    document.addEventListener('visibilitychange', onVisible)
    return () => {
      ++autostartRequest.current
      window.removeEventListener('focus', onFocus)
      document.removeEventListener('visibilitychange', onVisible)
    }
  }, [refreshAutostart])

  async function toggleAutostart(): Promise<void> {
    if (
      savingAutostart.current ||
      autostartLoading ||
      autostartEnabled === null
    )
      return
    savingAutostart.current = true
    const request = ++autostartRequest.current
    setAutostartSaving(true)
    setAutostartError('')
    try {
      const enabled = await desktopApi.setAutostartEnabled(!autostartEnabled)
      if (request === autostartRequest.current) setAutostartEnabled(enabled)
    } catch {
      // 写入失败后重新读取，避免把系统未接受的状态显示为已开启。
      let enabled: boolean | null = null
      try {
        enabled = await desktopApi.isAutostartEnabled()
      } catch {
        /* 保持未知状态 */
      }
      if (request === autostartRequest.current) {
        setAutostartEnabled(enabled)
        setAutostartError('更新开机自动启动失败，请重试')
      }
    } finally {
      savingAutostart.current = false
      if (request === autostartRequest.current) setAutostartSaving(false)
    }
  }

  const keyRequest = useRef(0)
  const loadApiKey = useCallback(async (): Promise<void> => {
    const request = ++keyRequest.current
    setKeyLoading(true)
    setKeyLoadFailed(false)
    setMessage('')
    try {
      const value = await desktopApi.getApiKey()
      if (request === keyRequest.current) setApiKey(value)
    } catch {
      if (request === keyRequest.current) {
        setKeyLoadFailed(true)
        setKeyStatus('error')
        setMessage('读取配置失败，请重新读取后再编辑')
      }
    } finally {
      if (request === keyRequest.current) setKeyLoading(false)
    }
  }, [])

  useEffect(() => {
    void loadApiKey()
    return () => {
      ++keyRequest.current
    }
  }, [loadApiKey])

  function updatePreference(patch: Partial<CalendarPreferences>): void {
    try {
      savePreferences(patch)
      setPreferenceMessage('已保存个性化设置')
    } catch {
      setPreferenceMessage('保存失败，请检查本地存储后重试')
    }
  }

  async function closeSettings(): Promise<void> {
    try {
      if (desktopRuntime) await desktopApi.closeCurrentWindow()
      else window.location.assign('./')
    } catch {
      setCloseError('关闭失败，请重试')
    }
  }

  async function saveApiKey(): Promise<void> {
    if (busy || keyLoading || keyLoadFailed) return
    setBusy(true)
    setMessage('')

    try {
      await desktopApi.setApiKey(apiKey.trim())
      setApiKey(apiKey.trim())
      setKeyVisible(false)
      setKeyStatus('success')
      setMessage(apiKey.trim() ? text.apiKeySaved : text.apiKeyCleared)
    } catch {
      setKeyStatus('error')
      setMessage('操作失败，请重试')
    } finally {
      setBusy(false)
    }
  }

  async function clearApiKey(): Promise<void> {
    if (busy || keyLoading || keyLoadFailed) return
    setBusy(true)
    setMessage('')

    try {
      await desktopApi.setApiKey('')
      setApiKey('')
      setKeyVisible(false)
      setKeyStatus('success')
      setMessage(text.apiKeyCleared)
    } catch {
      setKeyStatus('error')
      setMessage('操作失败，请重试')
    } finally {
      setBusy(false)
    }
  }

  return (
    <main className="settings-shell">
      <section className="settings-window">
        <aside className="settings-sidebar">
          <div className="settings-brand" data-tauri-drag-region>
            <img src="./calendar-icon.svg" alt="" />
            <span>
              OpenCalendar<small>偏好设置</small>
            </span>
          </div>
          <nav
            aria-label="设置分类"
            onKeyDown={(event) => {
              const keys = ['ArrowDown', 'ArrowUp', 'Home', 'End']
              if (!keys.includes(event.key)) return
              const buttons = Array.from(event.currentTarget.querySelectorAll('button'))
              const index = buttons.findIndex((button) => button === event.target)
              const next =
                event.key === 'Home'
                  ? 0
                  : event.key === 'End'
                    ? settingsPages.length - 1
                    : (index +
                        (event.key === 'ArrowDown' ? 1 : -1) +
                        settingsPages.length) %
                      settingsPages.length
              event.preventDefault()
              buttons[next].focus()
              buttons[next].click()
            }}
          >
            {settingsPages.map((item) => (
              <button
                key={item.id}
                type="button"
                className="settings-nav-item"
                aria-current={page === item.id ? 'page' : undefined}
                aria-controls={`settings-${item.id}`}
                onClick={() => {
                  setPage(item.id)
                  setKeyVisible(false)
                }}
              >
                <SettingsIcon name={item.icon} />
                <span>{item.label}</span>
              </button>
            ))}
          </nav>
        </aside>
        <div className="settings-content">
          <header className="settings-page-header" data-tauri-drag-region>
            <h1 data-tauri-drag-region>
              {settingsPages.find((item) => item.id === page)?.label}
            </h1>
            <button
              type="button"
              className="settings-close-button"
              aria-label="关闭设置"
              title="关闭设置"
              disabled={preventClose}
              onClick={() => void closeSettings()}
            >
              <svg
                width="12"
                height="12"
                viewBox="0 0 16 16"
                fill="none"
                stroke="currentColor"
                strokeWidth="1.5"
                strokeLinecap="round"
                aria-hidden="true"
              >
                <path d="m4 4 8 8M12 4l-8 8" />
              </svg>
            </button>
          </header>
          <div
            className="settings-page"
            id="settings-appearance"
            hidden={page !== 'appearance'}
          >
            <figure className="settings-preview">
              <figcaption>
                <div>月历预览 <span>2026年2月</span></div>
                <div className="week-start" role="group" aria-label="每周起始日">
                  <span>每周起始日</span>
                  {(['sunday', 'monday'] as const).map(weekStart => (
                    <button
                      type="button"
                      key={weekStart}
                      data-week-start={weekStart}
                      aria-pressed={preferences.weekStart === weekStart}
                      onClick={() => updatePreference({ weekStart })}
                    >
                      {weekStart === 'sunday' ? '周日' : '周一'}
                    </button>
                  ))}
                </div>
              </figcaption>
              <div className="month-grid" aria-hidden="true">
                {preview.map((day, index) => (
                  <div key={day.key}>
                    <div className={classNames('week-day', [0, 6].includes(day.date.getDay()) && 'weekend')}>
                      周{weekDays[index]}
                    </div>
                    <span className={classNames(
                      'day-cell',
                      day.isToday && 'is-today',
                      day.kind === 'holiday' && 'is-holiday',
                    )}>
                      <DayLabel day={day} preferences={preferences} />
                    </span>
                  </div>
                ))}
              </div>
            </figure>
            <section
              className="settings-group settings-appearance-group"
              aria-label="日历显示"
            >
              {(
                [
                  ['showLunar', '显示农历', '在日期下方显示农历或内置节日名称'],
                  [
                    'showBadges',
                    '显示休班标记',
                    '以「休」「班」区分放假和调休补班',
                  ],
                ] as const
              ).map(([key, title, description]) => (
                <div className="settings-toggle-row" key={key}>
                  <div>
                    <strong id={`preference-${key}`}>{title}</strong>
                    <p className="settings-hint" id={`preference-${key}-hint`}>
                      {description}
                    </p>
                  </div>
                  <button
                    type="button"
                    role="switch"
                    className="settings-switch"
                    aria-labelledby={`preference-${key}`}
                    aria-describedby={`preference-${key}-hint`}
                    aria-checked={preferences[key]}
                    onClick={() => updatePreference({ [key]: !preferences[key] })}
                  >
                    <span />
                  </button>
                </div>
              ))}
            </section>
            {supportsTrayAppearance && (
              <TrayAppearance
                style={preferences.trayStyle}
                format={preferences.trayFormat}
                clock={preferences.trayClock}
                clockFormat={preferences.trayClockFormat}
                background={preferences.trayBackground}
                foreground={preferences.trayForeground}
                onChange={updatePreference}
              />
            )}
            <p className="settings-footnote" role="status">
              {preferenceMessage || '更改会自动保存，并同步到月历。'}
            </p>
          </div>
          <div
            className="settings-page"
            id="settings-subscriptions"
            hidden={page !== 'subscriptions'}
          >
            <SubscriptionSettings onBusyChange={setSubscriptionBusy} />
          </div>
          <div
            className="settings-page"
            id="settings-startup"
            hidden={page !== 'startup'}
          >
            <section
              className="settings-group settings-startup"
              aria-labelledby="autostart-label"
            >
              <div className="settings-toggle-row">
                <div>
                  <strong id="autostart-label">开机自动启动</strong>
                  <p className="settings-hint">登录电脑后在后台运行 OpenCalendar。</p>
                </div>
                <button
                  type="button"
                  role="switch"
                  className="settings-switch"
                  aria-labelledby="autostart-label"
                  aria-describedby="autostart-status"
                  aria-checked={autostartEnabled === true}
                  aria-busy={autostartLoading || autostartSaving}
                  disabled={
                    !desktopRuntime ||
                    autostartLoading ||
                    autostartSaving ||
                    autostartEnabled === null
                  }
                  onClick={() => void toggleAutostart()}
                >
                  <span />
                </button>
              </div>
              <p
                className="settings-startup-status"
                id="autostart-status"
                role="status"
                data-enabled={autostartEnabled}
              >
                {!desktopRuntime
                  ? '浏览器预览不可用，请在桌面应用中设置'
                  : autostartSaving
                    ? '正在更新系统启动项…'
                    : autostartLoading
                      ? '正在检测系统启动项…'
                      : autostartEnabled === null
                        ? '启动状态未知'
                        : autostartEnabled
                          ? '已开启，下次登录时自动启动'
                          : '未开启'}
              </p>
              {autostartError && (
                <div className="settings-startup-error" role="alert">
                  <span>{autostartError}</span>
                  <button type="button" onClick={() => void refreshAutostart()}>
                    重新检测
                  </button>
                </div>
              )}
            </section>
            <div className="settings-usage">
              <h2>从托盘打开日历</h2>
              <div className="settings-group">
                <div><SettingsIcon name="calendar" />点击日期图标<span>显示或隐藏月历</span></div>
                <div><SettingsIcon name="menu" />右键点击图标<span>打开托盘菜单</span></div>
              </div>
            </div>
          </div>
          <div
            className="settings-page"
            id="settings-almanac"
            hidden={page !== 'almanac'}
          >
            <div className="settings-intro">
              <SettingsIcon name="calendar" />
              <div>
                <h2>每日黄历</h2>
                <p>在日期详情中查看宜忌、干支和生肖。</p>
              </div>
            </div>
            <form
              className="settings-group"
              aria-busy={busy || keyLoading}
              onSubmit={(event) => {
                event.preventDefault()
                void saveApiKey()
              }}
            >
              <label className="settings-key-label" htmlFor="almanac-key">{text.apiKeyLabel}</label>
              <div className="settings-key">
                <input
                  id="almanac-key"
                  type={keyVisible ? 'text' : 'password'}
                  autoComplete="off"
                  disabled={busy || keyLoading || keyLoadFailed}
                  className="settings-input"
                  value={apiKey}
                  placeholder={
                    keyLoading ? '正在读取配置…' : '请输入 TianAPI Key'
                  }
                  spellCheck={false}
                  onChange={(event) => {
                    setApiKey(event.target.value)
                    setMessage('')
                  }}
                />
                <button
                  type="button"
                  disabled={keyLoading || keyLoadFailed}
                  aria-pressed={keyVisible}
                  aria-label={keyVisible ? '隐藏密钥' : '显示密钥'}
                  title={keyVisible ? '隐藏密钥' : '显示密钥'}
                  onClick={() => setKeyVisible((value) => !value)}
                >
                  <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" aria-hidden="true">
                    <path d="M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7S2 12 2 12Z" />
                    <circle cx="12" cy="12" r="3" />
                    {keyVisible && <path d="M3 3l18 18" />}
                  </svg>
                </button>
              </div>
              <p className="settings-hint">{text.apiKeyHint}</p>
              {keyLoadFailed && (
                <button
                  type="button"
                  className="settings-text-button"
                  onClick={() => void loadApiKey()}
                >
                  重新读取配置
                </button>
              )}
              <div className="settings-actions">
                <button
                  type="button"
                  className="settings-button"
                  disabled={busy || keyLoading || keyLoadFailed}
                  onClick={() => void clearApiKey()}
                >
                  {text.clear}
                </button>
                <button
                  type="submit"
                  className="settings-button primary"
                  disabled={busy || keyLoading || keyLoadFailed}
                >
                  {busy ? '保存中…' : text.save}
                </button>
              </div>
              {message && (
                <p
                  className="settings-feedback"
                  data-status={keyStatus}
                  role="status"
                >
                  {message}
                </p>
              )}
            </form>
            <p className="settings-footnote">
              农历、法定假期和节日订阅无需密钥。
            </p>
          </div>
          <div
            className="settings-page settings-about"
            id="settings-about"
            hidden={page !== 'about'}
          >
            <img
              className="settings-about-icon"
              src="./calendar-icon.svg"
              alt="OpenCalendar 图标"
            />
            <h2>OpenCalendar</h2>
            <p className="settings-about-description">
              常驻系统托盘的中文日历
            </p>
            <span className="settings-version">版本 {version}</span>
            <div className="settings-feature-grid settings-group">
              {[
                ['calendar', '农历月历', '公历与农历，一眼可见'],
                ['subscriptions', '节日订阅', '按地区或日历链接添加'],
                ['appearance', '黄历宜忌', '按需连接黄历服务'],
                ['power', '托盘常驻', '需要时，随手打开'],
              ].map(([icon, title, description]) => (
                <div className="settings-feature" key={title}>
                  <SettingsIcon name={icon} />
                  <strong>{title}</strong>
                  <small>{description}</small>
                </div>
              ))}
            </div>
            <p className="settings-about-repo">
              github.com/Xunzi229/opencalendar
            </p>
          </div>
          <footer className="settings-bottom-bar">
            <span role="status">
              {closeError || (page !== 'about' && `OpenCalendar · ${version}`)}
            </span>
            <button
              type="button"
              className="settings-button"
              disabled={preventClose}
              onClick={() => void closeSettings()}
            >
              {desktopRuntime ? '完成' : '返回日历'}
            </button>
          </footer>
        </div>
      </section>
    </main>
  )
}
