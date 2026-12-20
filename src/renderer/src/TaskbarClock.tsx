import { useEffect, useLayoutEffect, useRef, useState } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { defaultClockFormat, formatTrayDate } from './trayDate'
import { usePreferences } from './usePreferences'
import './taskbar-clock.css'

const positionKey = 'calendar.clock.position.v1'

export function TaskbarClock() {
  const { trayClockFormat, trayFormat } = usePreferences()
  const [now, setNow] = useState(() => new Date())
  const button = useRef<HTMLButtonElement>(null)
  const ratio = useRef<number | null>(null)
  const drag = useRef({ start: 0, offset: 0, moved: false })

  useEffect(() => {
    let timer: number
    const tick = () => {
      const time = new Date()
      setNow(time)
      timer = window.setTimeout(tick, 1000 - time.getMilliseconds())
    }
    tick()
    return () => window.clearTimeout(timer)
  }, [])

  useLayoutEffect(() => {
    const node = button.current!
    const saved = localStorage.getItem(positionKey)
    const value = Number(saved)
    if (saved !== null && value >= 0 && value <= 1) ratio.current = value

    let width = 0
    const resize = () => {
      const next = Math.ceil(node.getBoundingClientRect().width)
      if (width === next) return
      width = next
      void invoke('place_taskbar_clock', { width, ratio: ratio.current })
    }
    // 窗口首次定位前不可见，不能只等 ResizeObserver 的首帧通知。
    resize()
    const observer = new ResizeObserver(resize)
    observer.observe(node)
    return () => observer.disconnect()
  }, [])

  return (
    <button
      ref={button}
      className="taskbar-clock"
      type="button"
      title={formatTrayDate(trayFormat, now)}
      onPointerDown={event => {
        if (event.button !== 0) return
        event.currentTarget.setPointerCapture(event.pointerId)
        drag.current = {
          start: event.screenX,
          offset: event.clientX - event.currentTarget.offsetWidth / 2,
          moved: false,
        }
      }}
      onPointerMove={event => {
        if (!event.currentTarget.hasPointerCapture(event.pointerId)) return
        const point = drag.current
        if (!point.moved && Math.abs(event.screenX - point.start) < 3) return
        point.moved = true
        const center = (event.screenX - point.offset) / window.screen.width
        ratio.current = Math.max(0, Math.min(1, center))
        void invoke('place_taskbar_clock', {
          width: Math.ceil(event.currentTarget.getBoundingClientRect().width),
          ratio: ratio.current,
        })
      }}
      onPointerUp={event => {
        if (event.button === 0 && drag.current.moved) {
          localStorage.setItem(positionKey, String(ratio.current))
        }
      }}
      onClick={event => {
        if (!drag.current.moved || event.detail === 0) void invoke('toggle_clock_calendar')
      }}
      onContextMenu={event => {
        event.preventDefault()
        void invoke('clock_menu')
      }}
    >
      {formatTrayDate(trayClockFormat.trim() || defaultClockFormat, now)}
    </button>
  )
}
