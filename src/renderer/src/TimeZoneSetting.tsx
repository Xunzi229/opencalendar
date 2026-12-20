import { useLayoutEffect, useRef, useState } from 'react'
import { filterTimeZones, formatUtcOffset, timeZoneLabel, timeZoneOptions } from './timeZoneOptions'
import './time-zone.css'

export function TimeZoneSetting({ timeZone, offsetMinutes, onChange }: {
  timeZone: string
  offsetMinutes?: number
  onChange: (value: string) => void
}) {
  const input = useRef<HTMLInputElement>(null)
  const list = useRef<HTMLDivElement>(null)
  const [options, setOptions] = useState<ReturnType<typeof timeZoneOptions> | null>(null)
  const [query, setQuery] = useState('')
  const [active, setActive] = useState(0)
  const matches = options ? filterTimeZones(options, query) : []
  const offset = formatUtcOffset(offsetMinutes ?? -new Date().getTimezoneOffset())

  function open() {
    const zones = timeZoneOptions(new Date())
    setOptions(zones)
    setQuery('')
    setActive(Math.max(0, zones.findIndex(item => item.zone === timeZone)))
  }

  function select(zone: string) {
    if (zone !== timeZone) onChange(zone)
    input.current?.blur()
  }

  useLayoutEffect(() => {
    list.current?.children[active]?.scrollIntoView({ block: 'nearest' })
  }, [active, query, options])

  return (
    <div className="settings-toggle-row time-zone-setting">
      <label htmlFor="time-zone"><strong>时区</strong></label>
      <div className="time-zone-picker">
        <input
          id="time-zone"
          ref={input}
          role="combobox"
          autoComplete="off"
          spellCheck={false}
          aria-autocomplete="list"
          aria-expanded={!!options}
          aria-controls={options ? 'time-zone-list' : undefined}
          aria-activedescendant={matches[active] ? `zone-${active}` : undefined}
          aria-describedby={options ? undefined : 'time-zone-offset'}
          value={options ? query : timeZoneLabel(timeZone)}
          placeholder="搜索城市、时区或 UTC 时差"
          onFocus={open}
          onBlur={() => setOptions(null)}
          onChange={event => {
            setQuery(event.target.value)
            setActive(0)
          }}
          onKeyDown={event => {
            if (event.nativeEvent.isComposing) return
            if (event.key === 'Escape') {
              event.stopPropagation()
              event.currentTarget.blur()
            } else if (event.key === 'Enter' && matches[active]) {
              event.preventDefault()
              select(matches[active].zone)
            } else if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
              event.preventDefault()
              const step = event.key === 'ArrowDown' ? 1 : -1
              setActive(Math.max(0, Math.min(active + step, matches.length - 1)))
            }
          }}
        />
        {!options && <span id="time-zone-offset">{offset}</span>}
        <button type="button" tabIndex={-1} aria-label={options ? '收起时区列表' : '展开时区列表'}
          onMouseDown={event => event.preventDefault()}
          onClick={() => options ? input.current?.blur() : input.current?.focus()}>
          <span className="select-caret" aria-hidden="true" />
        </button>
        {options && (
          <div id="time-zone-list" className="picker-menu" role="listbox" aria-label="时区" ref={list}
            onMouseDown={event => event.preventDefault()}>
            {matches.map(({ zone, label, offset }, index) => (
              <div key={zone} id={`zone-${index}`} role="option" aria-selected={zone === timeZone}
                className={active === index ? 'is-active' : undefined} onClick={() => select(zone)}>
                <span title={zone || label}>{label}</span>
                <span>{offset}</span>
              </div>
            ))}
            {!matches.length && <div role="status">未找到匹配的时区</div>}
          </div>
        )}
      </div>
    </div>
  )
}
