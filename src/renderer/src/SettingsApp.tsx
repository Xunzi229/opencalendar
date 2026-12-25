import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react'
import { desktopApi, isTauriRuntime, supportsTrayAppearance } from './api/desktop'
import { buildMonthDays, buildHolidayMap, calendarClock, classNames, parseDate, text, weekDaysFor } from './calendar'
import { formatTrayDate } from './trayDate'
import { SettingsIcon, type SettingsIconName } from './SettingsIcon'
import { glassLight } from './glassLight'
import { DayLabel } from './DayLabel'
import { defaultPreferences, savePreferences, type CalendarPreferences } from './preferences'
import { useHolidayData, usePreferences } from './usePreferences'
import { TimeZoneSetting } from './TimeZoneSetting'
import { useUpdate } from './useUpdate'
import { UpdatePanel } from './UpdatePanel'
import { SubscriptionSettings } from './SubscriptionSettings'
import { TrayAppearance } from './TrayAppearance'
import { version } from '../../../package.json'

type SettingsPage = 'appearance' | 'subscriptions' | 'almanac' | 'startup' | 'about'
const settingsPages: { id: SettingsPage; label: string; icon: SettingsIconName }[] = [
  { id: 'appearance', label: '个性化', icon: 'appearance' },
  { id: 'subscriptions', label: '节日订阅', icon: 'subscriptions' },
  { id: 'almanac', label: '黄历服务', icon: 'almanac' },
  { id: 'startup', label: '启动项', icon: 'power' },
  { id: 'about', label: '关于', icon: 'info' },
]

const windowColors = [
  ['#ffffff', '纯白'],
  ['#e0efff', '雾蓝'],
  ['#dcf5eb', '薄荷绿'],
  ['#fce6ed', '浅粉'],
  ['#202534', '深灰蓝'],
  [defaultPreferences.windowBackground, '渐变玻璃（默认，跟随系统深浅色）'],
] as const

export function SettingsApp(): React.ReactElement {
  const [page, setPage] = useState<SettingsPage>(() =>
    new URLSearchParams(window.location.search).get('page') === 'subscriptions'
      ? 'subscriptions'
      : 'appearance',
  )
  const pageIndex = settingsPages.findIndex(item => item.id === page)
  const [subscriptionBusy, setSubscriptionBusy] = useState(false)
  const preferences = usePreferences()
  const { windowBackground } = preferences
  const { timeZone, holidaysEnabled, showAlmanac, almanacSource } = preferences
  const tianApiEnabled = showAlmanac && almanacSource === 'tianapi'
  const holidaySource = useHolidayData(holidaysEnabled)
  const update = useUpdate()
  const [clock, setClock] = useState(() => calendarClock(new Date(), timeZone))
  const today = useMemo(() => parseDate(clock.dateKey), [clock.dateKey])
  useEffect(() => {
    let midnight: number
    function refreshToday() {
      const now = new Date()
      const nextClock = calendarClock(now, timeZone)
      setClock(previous => previous.dateKey === nextClock.dateKey && previous.offsetMinutes === nextClock.offsetMinutes
        ? previous : nextClock)
      window.clearTimeout(midnight)
      const next = nextClock.offsetMinutes === undefined
        ? new Date(now.getFullYear(), now.getMonth(), now.getDate() + 1).getTime()
        : Date.parse(nextClock.dateKey) + 86_400_000 - nextClock.offsetMinutes * 60_000
      midnight = window.setTimeout(refreshToday, next - now.getTime())
    }
    refreshToday()
    const unsubscribe = desktopApi.onClockChanged(refreshToday)
    window.addEventListener('focus', refreshToday)
    return () => {
      window.clearTimeout(midnight)
      unsubscribe()
      window.removeEventListener('focus', refreshToday)
    }
  }, [timeZone])
  const dateIcon = (
    <time className="settings-date-icon" dateTime={clock.dateKey}
      aria-label={formatTrayDate('今天 M月D日 dddd', today)}>
      <span>{formatTrayDate('ddd', today)}</span>
      <strong>{today.getDate()}</strong>
    </time>
  )
  const weekDays = weekDaysFor(preferences.weekStart)
  // 固定在春节前有补班的这一周，切换起始日后仍能预览休班标记。
  const preview = useMemo(() => {
    const holidays = buildHolidayMap(2026, holidaySource?.holidayRangesByYear[2026])
    const days = buildMonthDays(2026, 2, holidays, new Date(2026, 1, 11), preferences.weekStart)
    const start = Math.floor(days.findIndex(day => day.isToday) / 7) * 7
    return days.slice(start, start + 7)
  }, [preferences.weekStart, holidaySource])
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
    if (!tianApiEnabled) {
      setKeyVisible(false)
      return
    }
    void loadApiKey()
    return () => {
      ++keyRequest.current
    }
  }, [tianApiEnabled, loadApiKey])

  function updatePreference(patch: Partial<CalendarPreferences>): void {
    try {
      savePreferences(patch)
      setPreferenceMessage('')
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
      <section className="settings-window" {...glassLight}>
        <aside className="settings-sidebar">
          <div className="settings-brand" data-tauri-drag-region>
            {dateIcon}
            <span>
              OpenCalendar<small>偏好设置</small>
            </span>
          </div>
          <nav
            aria-label="设置分类"
            style={{ '--page-index': pageIndex } as React.CSSProperties}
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
                data-update={item.id === 'about' ? update.available : undefined}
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
              {settingsPages[pageIndex].label}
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
              <TimeZoneSetting
                timeZone={timeZone}
                offsetMinutes={clock.offsetMinutes}
                onChange={value => updatePreference({ timeZone: value })}
              />
              <div className="settings-toggle-row window-background">
                <strong id="window-background-label">全局底色</strong>
                <div role="group" aria-labelledby="window-background-label">
                  {windowColors.map(([color, name]) => (
                    <button
                      type="button"
                      key={color}
                      title={name}
                      aria-label={name}
                      aria-pressed={windowBackground === color}
                      style={{ background: color === 'glass' ? 'var(--glass-gradient)' : color }}
                      onClick={() => updatePreference({ windowBackground: color })}
                    />
                  ))}
                  <label title="自定义底色" data-custom={!windowColors.some(([color]) => color === windowBackground)}>
                    <input
                      type="color"
                      aria-label="自定义底色"
                      value={windowBackground === 'glass' ? '#ffffff' : windowBackground}
                      onChange={event => updatePreference({ windowBackground: event.target.value })}
                    />
                  </label>
                </div>
              </div>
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
                      {key === 'showBadges' && !holidaysEnabled ? '请先在「节日订阅」中启用法定节假日' : description}
                    </p>
                  </div>
                  <button
                    type="button"
                    role="switch"
                    className="settings-switch"
                    aria-labelledby={`preference-${key}`}
                    aria-describedby={`preference-${key}-hint`}
                    disabled={key === 'showBadges' && !holidaysEnabled}
                    aria-checked={preferences[key] && (key !== 'showBadges' || holidaysEnabled)}
                    onClick={() => updatePreference({ [key]: !preferences[key] })}
                  >
                    <span />
                  </button>
                </div>
              ))}
            </section>
            {supportsTrayAppearance && (
              <TrayAppearance
                today={today}
                offsetMinutes={clock.offsetMinutes}
                style={preferences.trayStyle}
                format={preferences.trayFormat}
                clock={preferences.trayClock}
                clockFormat={preferences.trayClockFormat}
                windowBackground={windowBackground}
                dark={preferences.dark}
                background={preferences.trayBackground}
                foreground={preferences.trayForeground}
                onChange={updatePreference}
              />
            )}
            <p className="settings-footnote" role="status">
              {preferenceMessage || '更改会自动保存，并同步到月历和菜单栏。'}
            </p>
          </div>
          <div
            className="settings-page"
            id="settings-subscriptions"
            hidden={page !== 'subscriptions'}
          >
            <section className="settings-group settings-toggle-row holiday-setting">
              <div>
                <strong id="holiday-setting-label">启用法定节假日</strong>
                <p className="settings-hint" id="holiday-setting-hint">中国大陆放假调休和假期倒计时，独立于下方订阅。</p>
              </div>
              <button
                type="button"
                className="settings-switch"
                role="switch"
                aria-labelledby="holiday-setting-label"
                aria-describedby="holiday-setting-hint"
                aria-checked={holidaysEnabled}
                onClick={() => updatePreference({ holidaysEnabled: !holidaysEnabled })}
              >
                <span />
              </button>
            </section>
            {preferenceMessage && <p role="alert" className="settings-feedback" data-status="error">{preferenceMessage}</p>}
            <SubscriptionSettings
              timeZone={timeZone}
              onBusyChange={setSubscriptionBusy}
              removedPresets={preferences.removedAppleCalendarUrls}
              onRemovedPresetsChange={removedAppleCalendarUrls => updatePreference({ removedAppleCalendarUrls })}
            />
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
                <div><SettingsIcon name="tray" />点击日期图标<span>显示或隐藏月历</span></div>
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
              <SettingsIcon name="almanac" />
              <div>
                <h2 id="almanac-label">显示每日黄历</h2>
                <p>在日期详情中查看宜忌、干支和生肖。</p>
              </div>
              <button
                type="button"
                className="settings-switch"
                role="switch"
                aria-labelledby="almanac-label"
                aria-checked={showAlmanac}
                disabled={busy}
                onClick={() => updatePreference({ showAlmanac: !showAlmanac })}
              >
                <span />
              </button>
            </div>
            {showAlmanac && (
              <section className="settings-group settings-toggle-row">
                <strong>数据源</strong>
                <div className="week-start" role="group" aria-label="黄历数据源">
                  <button
                    type="button"
                    aria-pressed={almanacSource === 'local'}
                    disabled={busy}
                    onClick={() => updatePreference({ almanacSource: 'local' })}
                  >
                    本地离线
                  </button>
                  <button
                    type="button"
                    aria-pressed={tianApiEnabled}
                    aria-expanded={tianApiEnabled}
                    aria-controls="tianapi-settings"
                    onClick={() => updatePreference({ almanacSource: 'tianapi' })}
                  >
                    TianAPI
                  </button>
                </div>
              </section>
            )}
            {preferenceMessage && <p role="alert" className="settings-feedback" data-status="error">{preferenceMessage}</p>}
            {showAlmanac && almanacSource === 'local' && (
              <p className="settings-footnote">在本机计算黄历，无需联网或填写密钥。</p>
            )}
            <form
              id="tianapi-settings"
              hidden={!tianApiEnabled}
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
          </div>
          <div
            className="settings-page settings-about"
            id="settings-about"
            hidden={page !== 'about'}
          >
            <div className="about-brand">
              {dateIcon}
              <div>
                <h2>OpenCalendar</h2>
                <span className="settings-version">版本 {version}</span>
              </div>
            </div>
            <UpdatePanel
              update={update}
              automatic={preferences.autoCheckUpdates}
              onToggle={() => updatePreference({ autoCheckUpdates: !preferences.autoCheckUpdates })}
            />
            <div className="settings-feature-grid settings-group">
              {([
                ['lunar', '农历月历', '公历与农历，一眼可见'],
                ['subscriptions', '节日订阅', '按地区或日历链接添加'],
                ['almanac', '黄历宜忌', '本地计算或在线查询'],
                ['tray', '托盘常驻', '需要时，随手打开'],
              ] as const).map(([icon, title, description]) => (
                <div className="settings-feature" key={title}>
                  <SettingsIcon name={icon} />
                  <strong>{title}</strong>
                  <small>{description}</small>
                </div>
              ))}
            </div>
          </div>
          <footer className="settings-bottom-bar">
            <span role="status">
              {closeError || (page === 'about'
                ? <span className="settings-about-repo">github.com/Xunzi229/opencalendar</span>
                : `OpenCalendar · ${version}`)}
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
