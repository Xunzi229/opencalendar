import { createRoot } from 'react-dom/client'
import { isTauriRuntime } from './api/desktop'
import { CalendarApp } from './CalendarApp'
import { SettingsApp } from './SettingsApp'
import { TrayMenu } from './TrayMenu'
import './styles.css'

document.documentElement.dataset.runtime = isTauriRuntime()
  ? 'desktop'
  : 'browser'

if (navigator.userAgent.includes('Windows')) {
  document.documentElement.dataset.platform = 'windows'
}

const view = new URLSearchParams(window.location.search).get('view')
const App = view === 'tray-menu' ? TrayMenu : view === 'settings' ? SettingsApp : CalendarApp

createRoot(document.getElementById('root')!).render(<App />)
