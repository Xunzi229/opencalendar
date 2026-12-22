import { useEffect, useRef, type KeyboardEvent } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { isTauriRuntime } from './api/desktop'
import './tray-menu.css'

const reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)')

const items = [
  { id: 'show', label: '显示日历', icon: <>
    <rect x="2.5" y="4.5" width="19" height="17" rx="3.5" />
    <path d="M7.5 2v5m9-5v5M3 10h18" />
    <circle cx="12" cy="15.75" r="2.25" fill="#e5484d" stroke="none" />
  </> },
  { id: 'settings', label: '设置…', icon: <>
    <circle cx="12" cy="12" r="3.5" />
    <path d="m10 2-.6 2.5-2.1 1.2-2.5-.6-2 3.5 1.8 1.9v3L2.8 15.4l2 3.5 2.5-.6 2.1 1.2.6 2.5h4l.6-2.5 2.1-1.2 2.5.6 2-3.5-1.8-1.9v-3l1.8-1.9-2-3.5-2.5.6-2.1-1.2L14 2Z" />
  </> },
  { id: 'quit', label: '退出 OpenCalendar', icon: <path d="M12 2v9M6 5.5a9 9 0 1 0 12 0" /> },
] as const

function select(action: typeof items[number]['id'] | 'dismiss') {
  if (isTauriRuntime()) {
    void invoke('tray_menu_action', { action })
  } else if (action === 'settings' || action === 'show') {
    window.location.assign(action === 'settings' ? './?view=settings' : './')
  } else {
    window.close()
  }
}

export function TrayMenu() {
  const menu = useRef<HTMLDivElement>(null)
  useEffect(() => {
    const reset = () => {
      const panel = menu.current!
      panel.style.removeProperty('--light-x')
      panel.style.removeProperty('--light-y')
      panel.style.removeProperty('--row-y')
      panel.focus()
    }
    reset()
    window.addEventListener('focus', reset)
    return () => window.removeEventListener('focus', reset)
  }, [])

  function navigate(event: KeyboardEvent<HTMLDivElement>) {
    const buttons = Array.from(event.currentTarget.querySelectorAll('button'))
    const index = buttons.findIndex(button => button === event.target)
    const last = buttons.length - 1
    switch (event.key) {
      case 'Home': buttons[0].focus(); break
      case 'End': buttons[last].focus(); break
      case 'ArrowUp': buttons[index <= 0 ? last : index - 1].focus(); break
      case 'ArrowDown': buttons[(index + 1) % buttons.length].focus(); break
      case 'Tab':
      case 'Escape': select('dismiss'); break
      default: return
    }
    event.preventDefault()
  }

  return (
    <div ref={menu} className="tray-menu" role="menu" aria-label="OpenCalendar" tabIndex={-1}
      onKeyDown={navigate}
      onContextMenu={event => event.preventDefault()}
      onPointerLeave={event => event.currentTarget.focus()}
      onPointerMove={event => {
        const panel = event.currentTarget
        if (!reducedMotion.matches) {
          const bounds = panel.getBoundingClientRect()
          panel.style.setProperty('--light-x', `${event.clientX - bounds.left}px`)
          panel.style.setProperty('--light-y', `${event.clientY - bounds.top}px`)
        }
        if (event.target instanceof HTMLElement && event.target !== document.activeElement) {
          event.target.focus()
        }
      }}
    >
      {items.map(({ id, label, icon }) => (
        <button key={id} type="button" role="menuitem" tabIndex={-1}
          onFocus={event => menu.current?.style.setProperty('--row-y', `${event.currentTarget.offsetTop}px`)}
          onClick={() => select(id)}
        >
          <svg width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor"
            strokeWidth="1.85" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
            {icon}
          </svg>
          {label}
        </button>
      ))}
    </div>
  )
}
