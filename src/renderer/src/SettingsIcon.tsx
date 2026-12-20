import type { ReactElement } from 'react'
import './settings-icons.css'

const symbols = {
  appearance: (
    <>
      <path d="M2.5 6h3m5 0h7m-15 8h7m5 0h3" />
      <circle cx="8" cy="6" r="2.5" />
      <circle cx="12" cy="14" r="2.5" />
    </>
  ),
  subscriptions: (
    <>
      <rect x="2.5" y="4" width="15" height="13.5" rx="3" />
      <path d="M6.5 2v4m7-4v4m-11 2h15M10 10.5V15m-2.25-2.25h4.5" />
    </>
  ),
  almanac: (
    <>
      <circle cx="10" cy="10" r="3.75" />
      <path d="M10 1.75v1.5M10 16.75v1.5M1.75 10h1.5M16.75 10h1.5M4.2 4.2l1.1 1.1m9.4 9.4 1.1 1.1m0-11.6-1.1 1.1m-9.4 9.4-1.1 1.1" />
    </>
  ),
  lunar: (
    <>
      <path d="M8 2.5A7.65 7.65 0 1 0 17.5 12 7.25 7.25 0 0 1 8 2.5Z" />
      <path d="M14.5 2.75v4.5M12.25 5h4.5" />
    </>
  ),
  tray: (
    <>
      <rect x="2" y="3.5" width="16" height="13" rx="2.75" />
      <path d="M2 8.5h16M12 6h.01M15 6h.01" />
    </>
  ),
  power: <path d="M10 2v7.5M5.5 5a7 7 0 1 0 9 0" />,
  info: (
    <>
      <circle cx="10" cy="10" r="7.75" />
      <path d="M10 9.5V14" />
      <circle cx="10" cy="6.25" r="1" fill="currentColor" stroke="none" />
    </>
  ),
  menu: <path d="M3 5h14M3 10h14M3 15h14" />,
}

export type SettingsIconName = keyof typeof symbols

export function SettingsIcon({ name }: { name: SettingsIconName }): ReactElement {
  return (
    <svg
      className="settings-icon"
      width="24"
      height="24"
      viewBox="0 0 20 20"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.55"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      {symbols[name]}
    </svg>
  )
}
