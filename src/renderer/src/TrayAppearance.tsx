import { useEffect, useMemo, useRef, useState } from 'react'
import { desktopApi } from './api/desktop'
import { parseDate } from './calendar'
import type { CalendarPreferences, TrayStyle } from './preferences'
import { defaultClockFormat, formatTrayDate, trayPreview } from './trayDate'
import './tray-appearance.css'

const styles = [
  ['original', '原始样式'],
  ['day', '纯日号'],
  ['monthDay', '月/日'],
  ['weekday', '星期'],
] as const

const clockHint = navigator.userAgent.includes('Windows')
  ? '用可拖动的任务栏时钟替换图标，左键看日历，右键打开菜单。'
  : navigator.userAgent.includes('Macintosh')
    ? '用菜单栏时钟替换日历图标。'
    : '能否显示取决于桌面面板。'

export function TrayAppearance({ style, format, clock, clockFormat, onChange }: {
  style: TrayStyle
  format: string
  clock: boolean
  clockFormat: string
  onChange: (patch: Partial<CalendarPreferences>) => void
}) {
  const [today, setToday] = useState(() => new Date())
  useEffect(() => desktopApi.onClockChanged(({ dateKey }) => setToday(parseDate(dateKey))), [])
  const options = useMemo(() => styles.map(([id, label]) => ({
    id, label, src: trayPreview(id, today),
  })), [today])
  const selected = options.find(item => item.id === style)!

  return (
    <details
      className="settings-group tray-appearance"
      onToggle={({ currentTarget }) => {
        if (currentTarget.open) currentTarget.scrollIntoView({ block: 'start' })
      }}
    >
      <summary>
        {clock ? (
          <svg width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.5" aria-hidden="true">
            <circle cx="10" cy="10" r="8" />
            <path d="M10 5v5l3 2" strokeLinecap="round" />
          </svg>
        ) : (
          <img src={selected.src} width="20" height="20" alt="" />
        )}
        <strong>托盘图标</strong>
        {clock ? '常驻时钟' : selected.label}
        <span className="select-caret" aria-hidden="true" />
      </summary>
      <div className="tray-styles" role="group" aria-label="图标样式">
        {options.map(({ id, label, src }) => (
          <button
            type="button"
            key={id}
            data-tray-style={id}
            aria-pressed={style === id}
            onClick={() => onChange({ trayStyle: id })}
          >
            <img src={src} width="24" height="24" alt="" />
            {label}
          </button>
        ))}
      </div>
      <div className="settings-toggle-row tray-clock-row">
        <div>
          <strong id="tray-clock-label">常驻时钟</strong>
          <p className="settings-hint" id="tray-clock-hint">
            {clockHint}{clock && '关闭时钟后恢复所选图标。'}
          </p>
        </div>
        <button
          id="tray-clock"
          type="button"
          role="switch"
          className="settings-switch"
          aria-labelledby="tray-clock-label"
          aria-describedby="tray-clock-hint"
          aria-checked={clock}
          onClick={() => onChange({ trayClock: !clock })}
        >
          <span />
        </button>
      </div>
      {clock && (
        <>
          <input
            id="tray-clock-format"
            className="settings-input"
            aria-label="常驻时钟格式"
            aria-describedby="tray-time-hint tray-date-hint"
            value={clockFormat}
            onChange={event => onChange({ trayClockFormat: event.target.value })}
            maxLength={48}
            placeholder={defaultClockFormat}
            spellCheck={false}
          />
          <ClockPreview format={clockFormat} />
          <p className="settings-hint" id="tray-time-hint">时 HH / H　分 mm / m　秒 ss / s</p>
        </>
      )}
      <label className="tray-hover-label" htmlFor="tray-date-format">悬停日期格式</label>
      <input
        id="tray-date-format"
        className="settings-input"
        value={format}
        onChange={event => onChange({ trayFormat: event.target.value })}
        maxLength={32}
        placeholder="日历 · YYYY-MM-DD"
        aria-describedby="tray-date-hint"
        spellCheck={false}
      />
      <output htmlFor="tray-date-format">{formatTrayDate(format, today)}</output>
      <p className="settings-hint" id="tray-date-hint">
        年 YYYY / YY　月 MM / M　日 DD / D<br />
        星期 ddd（{formatTrayDate('ddd', today)}）或 dddd（{formatTrayDate('dddd', today)}）。留空使用默认格式。
      </p>
      <button
        type="button"
        className="settings-text-button tray-reset"
        onClick={() => onChange({
          trayStyle: 'original', trayFormat: '', trayClock: false, trayClockFormat: '',
        })}
      >
        恢复托盘默认设置
      </button>
    </details>
  )
}

function ClockPreview({ format }: { format: string }) {
  const [now, setNow] = useState(() => new Date())
  const preview = useRef<HTMLOutputElement>(null)

  useEffect(() => {
    let timer: number
    const observer = new IntersectionObserver(([entry]) => {
      window.clearInterval(timer)
      if (!entry.isIntersecting) return
      setNow(new Date())
      timer = window.setInterval(() => setNow(new Date()), 1000)
    })
    observer.observe(preview.current!)
    return () => {
      observer.disconnect()
      window.clearInterval(timer)
    }
  }, [])

  return (
    <output ref={preview} htmlFor="tray-clock-format" aria-live="off">
      {formatTrayDate(format.trim() || defaultClockFormat, now)}
    </output>
  )
}
