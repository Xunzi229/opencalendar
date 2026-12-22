import { useState } from 'react'
import { desktopApi, isTauriRuntime } from './api/desktop'
import type { useUpdate } from './useUpdate'
import './update.css'

interface UpdatePanelProps {
  update: ReturnType<typeof useUpdate>
  automatic: boolean
  onToggle: () => void
}

export function UpdatePanel({ update, automatic, onToggle }: UpdatePanelProps) {
  const { available, result, checkNow } = update
  const { latest } = result
  const [checking, setChecking] = useState(false)
  const [openError, setOpenError] = useState(false)
  const desktop = isTauriRuntime()

  async function check() {
    setChecking(true)
    setOpenError(false)
    await checkNow()
    setChecking(false)
  }

  async function open(version: string, download: boolean) {
    setOpenError(false)
    try {
      await desktopApi.openUpdate(version, download)
    } catch {
      setOpenError(true)
    }
  }

  const status = checking ? '正在检查更新…'
    : available ? `发现新版本 ${available}`
    : result.failed ? '检查更新失败'
    : result.latest ? '已是最新版本' : '软件更新'

  return (
    <section className="settings-group update-panel" aria-label="软件更新">
      <div className="settings-toggle-row">
        <div>
          <strong role="status">{status}</strong>
          <p className="settings-hint">
            {available && !result.failed ? '下载完成后，请先退出当前应用'
              : result.failed ? '请检查网络连接后重试'
              : result.date ? `上次检查 · ${result.date}` : '从 GitHub 获取最新正式版'}
          </p>
        </div>
        {available && desktop ? (
          <button className="settings-button primary" disabled={checking} onClick={() => void open(available, true)}>下载更新</button>
        ) : (
          <button className="settings-button primary" disabled={checking} onClick={() => void check()}>
            {checking ? '检查中…' : result.failed ? '重新检查' : '检查更新'}
          </button>
        )}
      </div>
      {desktop && (
        <div className="settings-toggle-row">
          <span>每天自动检查更新</span>
          <button className="settings-switch" role="switch" aria-label="每天自动检查更新"
            aria-checked={automatic} onClick={onToggle}><span /></button>
        </div>
      )}
      {openError && <p className="settings-feedback" data-status="error" role="alert">无法打开浏览器，请前往 GitHub 下载。</p>}
      {latest && (
        <div className="update-links">
          <button className="settings-text-button" onClick={() => void open(latest, false)}>查看发布说明 ↗</button>
          {available && desktop && <button className="settings-text-button" disabled={checking} onClick={() => void check()}>重新检查</button>}
        </div>
      )}
    </section>
  )
}
