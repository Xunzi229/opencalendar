import type { ReactElement } from 'react'
import './settings-icons.css'

const calendarFrame = (
  <>
    <rect x="3" y="4.5" width="18" height="16.5" rx="4" />
    <path d="M7.5 2.5v4m9-4v4M3 10h18" />
  </>
)

const symbols: Record<string, ReactElement> = {
  appearance: (
    <>
      <path fill="#ffffff24" d="M12 2.5a9.5 9.5 0 1 0 0 19c2 0 2.8-1.7 1.8-3.3a2.2 2.2 0 0 1 2-3.4H18c2.2 0 3.5-1.5 3.5-3.6C21.5 6.3 17.1 2.5 12 2.5Z" />
      <path strokeWidth="3" d="M7 13h.01M8.5 8.5h.01M13 7h.01M17 10h.01" />
    </>
  ),
  subscriptions: (
    <>
      {calendarFrame}
      <path d="M12 13v5m-2.5-2.5h5" />
    </>
  ),
  calendar: (
    <>
      {calendarFrame}
      <path d="M7.5 14h.01M12 14h.01M16.5 14h.01M7.5 17.5h.01M12 17.5h.01" />
    </>
  ),
  power: <path strokeWidth="2.6" d="M12 2.5v9M6.5 5.5a9 9 0 1 0 11 0" />,
  info: (
    <>
      <circle cx="12" cy="12" r="9.5" fill="#ffffff24" />
      <path d="M10.5 11.5H12V17m-1.5 0h3" />
      <circle cx="12" cy="7.5" r="1.45" fill="currentColor" stroke="none" />
    </>
  ),
  menu: <path strokeWidth="2.6" d="M4 6h16M4 12h16M4 18h16" />,
}

export function SettingsIcon({ name }: { name: string }): ReactElement {
  return (
    <svg
      className={`settings-icon icon-${name}`}
      width="24"
      height="24"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2.25"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <g>{symbols[name]}</g>
    </svg>
  )
}
