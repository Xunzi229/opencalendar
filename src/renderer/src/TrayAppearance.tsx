import { useEffect, useMemo, useState } from 'react'
import { desktopApi } from './api/desktop'
import { parseDate } from './calendar'
import type { CalendarPreferences, TrayStyle } from './preferences'
import { formatTrayDate, trayPreview } from './trayDate'
import './tray-appearance.css'

const styles = [
  ['original', '原始样式'],
  ['day', '纯日号'],
  ['monthDay', '月/日'],
  ['weekday', '星期'],
] as const

export function TrayAppearance({ style, format, onChange }: {
  style: TrayStyle
  format: string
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
        if (currentTarget.open) currentTarget.scrollIntoView({ block: 'nearest' })
      }}
    >
      <summary>
        <img src={selected.src} width="20" height="20" alt="" />
        <strong>托盘图标</strong>
        {selected.label}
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
      <div className="settings-toggle-row">
        <label htmlFor="tray-date-format">悬停日期格式</label>
        <button
          type="button"
          className="settings-text-button tray-reset"
          onClick={() => onChange({ trayStyle: 'original', trayFormat: '' })}
        >
          恢复默认
        </button>
      </div>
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
    </details>
  )
}
