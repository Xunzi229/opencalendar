import { useEffect, useMemo, useRef, useState } from 'react'
import type { CalendarPreferences, TrayStyle } from './preferences'
import { defaultClockFormat, formatTrayDate, isDarkColor, trayClockPreview, trayPresetText, trayPreview } from './trayDate'
import { useTrayForeground } from './usePreferences'
import './tray-appearance.css'

const styles = [
  ['original', '原始样式'],
  ['day', '纯日号'],
  ['monthDay', '月/日'],
  ['weekday', '星期'],
] as const

const windows = navigator.userAgent.includes('Windows')
const mac = navigator.userAgent.includes('Macintosh')
const menuBarFormats = [
  ['HH:mm', '时分'],
  ['YYYY-MM-DD', '年月日'],
  ['M月D日 ddd HH:mm', '含星期'],
  [defaultClockFormat, '精确到秒'],
] as const
const clockHint = windows
  ? '所有文字横排一行，内容越长，字号越小。'
  : mac
    ? '菜单栏文字单行显示，自动适配系统外观。'
    : '能否显示取决于桌面面板。'

export function TrayAppearance({ today, offsetMinutes, style, format, clock, clockFormat, windowBackground, dark, background, foreground, onChange }: {
  today: Date
  offsetMinutes?: number
  style: TrayStyle
  format: string
  clock: boolean
  clockFormat: string
  windowBackground: string
  dark: boolean
  background: string
  foreground: string
  onChange: (patch: Partial<CalendarPreferences>) => void
}) {
  const ink = useTrayForeground(background, foreground)
  const options = useMemo(() => styles.map(([id, label]) => {
    if (mac && id !== 'original') return { id, label, text: trayPresetText(id, today) }
    if (windows && id !== 'original') {
      const text = trayPresetText(id, today)
      return { id, label, src: trayClockPreview(id === 'weekday' ? text.slice(1) : text, background, ink) }
    }
    const src = trayPreview(id, today, windowBackground, dark)
      ?? new URL(`../../../src-tauri/icons/dates/${today.getDate()}.png`, import.meta.url).href
    return { id, label, src }
  }), [today, windowBackground, dark, background, ink])
  const selected = options.find(item => item.id === style)!
  const [now, setNow] = useState(() => new Date())
  const preview = useRef<HTMLDivElement>(null)
  const activeFormat = clockFormat.trim() || defaultClockFormat
  const clockText = formatTrayDate(activeFormat, now, offsetMinutes)
  const followIcon = windows && clock && !format.trim()

  useEffect(() => {
    if (!clock) return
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
  }, [clock])

  return (
    <details
      className="settings-group tray-appearance"
      data-ink={windows && !background && foreground ? (isDarkColor(ink) ? 'dark' : 'light') : undefined}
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
        ) : selected.text ? (
          <span className="tray-menu-text">{selected.text}</span>
        ) : (
          <img src={selected.src} width="20" height="20" alt="" className={style === 'original' ? undefined : 'tray-text-icon'} />
        )}
        <strong>{mac ? '菜单栏显示' : '托盘图标'}</strong>
        {clock ? '自定义格式' : selected.label}
        <span className="select-caret" aria-hidden="true" />
      </summary>
      <div className="tray-styles" role="group" aria-label={mac ? '菜单栏样式' : '图标样式'}>
        {options.map(({ id, label, src, text }) => (
          <button
            type="button"
            key={id}
            data-tray-style={id}
            aria-pressed={!clock && style === id}
            onClick={() => onChange({ trayStyle: id, trayClock: false })}
          >
            {text ? <span className="tray-menu-text">{text}</span> : <img src={src} width="24" height="24" alt="" />}
            {label}
          </button>
        ))}
      </div>
      {windows && (clock || style !== 'original') && (
        <div className="tray-colors">
          <TrayColor name="background" value={background} initial="#2463ca" onChange={color => onChange({ trayBackground: color })} />
          <TrayColor name="foreground" value={foreground} initial={ink} onChange={color => onChange({ trayForeground: color })} />
        </div>
      )}
      <div className="settings-toggle-row tray-clock-row">
        <div>
          <strong id="tray-clock-label">自定义格式</strong>
          <p className="settings-hint" id="tray-clock-hint">{clockHint}</p>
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
      <div ref={preview}>
        {mac && (
          <div className="tray-clock-formats" role="group" aria-label="菜单栏常用格式">
            {menuBarFormats.map(([pattern, label]) => (
              <button
                type="button"
                key={pattern}
                data-clock-format={pattern}
                title={pattern}
                aria-pressed={clock && pattern === activeFormat}
                onClick={() => onChange({ trayClock: true, trayClockFormat: pattern })}
              >
                {label}
              </button>
            ))}
          </div>
        )}
        {clock && (
          <>
            <input
              id="tray-clock-format"
              className="settings-input"
              aria-label={mac ? '自定义菜单栏格式' : '自定义图标格式'}
              aria-describedby="tray-time-hint tray-date-hint"
              value={clockFormat}
              onChange={event => onChange({ trayClockFormat: event.target.value })}
              maxLength={48}
              placeholder={defaultClockFormat}
              spellCheck={false}
            />
            <ClockPreview text={clockText} background={background} foreground={ink} />
            <p className="settings-hint" id="tray-time-hint">
              试试 MM-DD 或 HH:mm:ss。时 HH / H　分 mm / m　秒 ss / s
            </p>
          </>
        )}
        <label className="tray-hover-label" htmlFor="tray-date-format">悬停日期格式</label>
        <input
          id="tray-date-format"
          className="settings-input"
          value={format}
          onChange={event => onChange({ trayFormat: event.target.value })}
          maxLength={32}
          placeholder={windows && clock ? '跟随图标完整文字' : '日历 · YYYY-MM-DD'}
          aria-describedby="tray-date-hint"
          spellCheck={false}
        />
        <output htmlFor="tray-date-format" aria-live="off">
          {followIcon ? clockText : formatTrayDate(format, clock ? now : new Date(), offsetMinutes)}
        </output>
      </div>
      <p className="settings-hint" id="tray-date-hint">
        年 YYYY / YY　月 MM / M　日 DD / D<br />
        星期 ddd（{formatTrayDate('ddd', today)}）或 dddd（{formatTrayDate('dddd', today)}）。<br />
        {windows && clock ? '留空时，悬停显示图标的完整文字。' : '留空使用默认格式。'}
      </p>
      <button
        type="button"
        className="settings-text-button tray-reset"
        onClick={() => onChange({
          trayStyle: 'original', trayFormat: '', trayClock: false, trayClockFormat: '',
          trayBackground: '', trayForeground: '',
        })}
      >
        {mac ? '恢复菜单栏默认设置' : '恢复托盘默认设置'}
      </button>
    </details>
  )
}

function TrayColor({ name, value, initial, onChange }: {
  name: 'background' | 'foreground'
  value: string
  initial: string
  onChange: (color: string) => void
}) {
  const background = name === 'background'
  const label = background ? '背景' : '文字'
  return (
    <div role="group" aria-label={label + '颜色'}>
      {label}
      <button type="button" data-tray-default={name} aria-pressed={!value} onClick={() => onChange('')}>
        {background ? '透明' : '自动'}
      </button>
      <button type="button" data-tray-custom={name} aria-pressed={!!value} onClick={() => onChange(value || initial)}>
        自定
      </button>
      {value && (
        <input
          type="color"
          id={`tray-${name}`}
          aria-label={`自定义${label}颜色`}
          title={`选择${label}颜色`}
          value={value}
          onChange={event => onChange(event.target.value)}
        />
      )}
    </div>
  )
}

function ClockPreview({ text, background, foreground }: { text: string; background: string; foreground: string }) {
  const icon = useMemo(() => windows ? trayClockPreview(text, background, foreground) : '', [text, background, foreground])
  return (
    <output className="tray-clock-preview" htmlFor="tray-clock-format" aria-live="off">
      {icon && (
        <>
          <img src={icon} width="16" height="16" alt="图标原尺寸" />
          <img src={icon} width="48" height="48" alt="图标放大三倍" />
        </>
      )}
      <span className={mac ? 'tray-menu-text' : undefined}>{text}</span>
    </output>
  )
}
