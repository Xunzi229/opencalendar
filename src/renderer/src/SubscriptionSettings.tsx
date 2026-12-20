import React, { useState } from 'react'
import { appleCalendars, subscriptionColors, type Subscription } from './subscriptions'
import { subscriptions, useSubscriptions } from './useSubscriptions'

type Draft = Pick<Subscription, 'name' | 'url' | 'color'> & { editing: boolean }

export function SubscriptionSettings({
  onBusyChange,
}: {
  onBusyChange: (busy: boolean) => void
}): React.ReactElement {
  const items = useSubscriptions()
  const [draft, setDraft] = useState<Draft | null>(null)
  const [confirmRemove, setConfirmRemove] = useState(false)
  const [pending, setPending] = useState('')
  const [error, setError] = useState('')
  const [message, setMessage] = useState('')
  const available = appleCalendars.filter(({ url }) => !items.some((item) => item.url === url))

  function showEditor(next: Draft | null) {
    setDraft(next)
    setConfirmRemove(false)
    setMessage('')
    setError('')
  }

  async function applyChange(key: string, action: () => void | Promise<void>, success: string) {
    setPending(key)
    onBusyChange(true)
    setError('')
    setMessage('')
    try {
      await action()
      showEditor(null)
      setMessage(success)
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : '操作失败，请重试')
    } finally {
      setPending('')
      onBusyChange(false)
    }
  }

  if (draft) {
    const { editing, url, name, color } = draft
    return (
      <form
        className="subscription-editor"
        aria-busy={!!pending}
        onSubmit={(event) => {
          event.preventDefault()
          if (editing) {
            void applyChange('save', () => subscriptions.update(url, { name: name.trim(), color }), '已保存更改')
          } else {
            void applyChange('add', () => subscriptions.add(draft), '已添加订阅')
          }
        }}
      >
        <h2>{editing ? '编辑订阅' : '通过链接订阅'}</h2>
        {editing ? (
          <p className="settings-hint">来源域名　{new URL(url).hostname}</p>
        ) : (
          <label className="settings-field">
            订阅地址
            <input
              autoFocus
              required
              className="settings-input"
              placeholder="https:// 或 webcal://"
              autoComplete="off"
              spellCheck={false}
              value={url}
              disabled={!!pending}
              onChange={(event) => {
                setError('')
                setDraft({ ...draft, url: event.target.value })
              }}
            />
          </label>
        )}
        <label className="settings-field">
          日历名称
          <input
            className="settings-input"
            value={name}
            placeholder="可选，默认使用订阅源名称"
            disabled={!!pending}
            onChange={(event) => setDraft({ ...draft, name: event.target.value })}
          />
        </label>
        <div className="subscription-colors" role="group" aria-label="日历颜色">
          标记颜色
          {subscriptionColors.map((option) => (
            <button
              key={option.value}
              type="button"
              style={{ backgroundColor: option.value }}
              aria-label={option.name}
              title={option.name}
              aria-pressed={color === option.value}
              disabled={!!pending}
              onClick={() => setDraft({ ...draft, color: option.value })}
            />
          ))}
        </div>
        {!editing && (
          <p className="settings-hint">仅导入 ICS 中的全天事件。链接和节日保存在本机，请使用可信来源。</p>
        )}
        {error && <p className="settings-feedback" data-status="error" role="alert">{error}</p>}
        {confirmRemove ? (
          <div className="subscription-actions">
            <span>移除订阅及本机缓存？</span>
            <button className="settings-button" type="button" onClick={() => setConfirmRemove(false)}>返回</button>
            <button
              type="button"
              className="settings-button remove-subscription"
              onClick={() => void applyChange('remove', () => subscriptions.remove(url), '已取消订阅')}
            >
              确认移除
            </button>
          </div>
        ) : (
          <div className="subscription-actions">
            {editing && (
              <button type="button" className="settings-text-button remove-subscription" onClick={() => setConfirmRemove(true)}>
                取消订阅
              </button>
            )}
            <button type="button" className="settings-button" disabled={!!pending} onClick={() => showEditor(null)}>取消</button>
            <button type="submit" className="settings-button primary" disabled={!!pending || (editing ? !name.trim() : !url.trim())}>
              {pending ? '正在读取…' : editing ? '保存' : '订阅'}
            </button>
          </div>
        )}
      </form>
    )
  }

  return (
    <div className="subscription-settings" aria-busy={!!pending}>
      <div className="subscription-heading">
        <h2>{items.length ? '我的订阅' : '添加节日日历'}</h2>
        <button
          className="settings-button"
          disabled={!!pending}
          onClick={() => showEditor({
            editing: false, url: '', name: '',
            color: subscriptionColors[items.length % subscriptionColors.length].value,
          })}
        >
          ＋ 订阅链接
        </button>
      </div>
      <p className="settings-hint">每天自动更新已显示的日历，不改变法定休班和假期倒计时。</p>
      {error && <p className="settings-feedback" role="alert" data-status="error">{error}</p>}
      {message && <p className="settings-feedback" role="status" data-status="success">{message}</p>}
      {items.length > 0 && (
        <section className="subscription-list" aria-label="我的订阅">
          {items.map(({ url, name, color, enabled, updatedAt, error: syncError }) => (
            <div className="subscription-row" key={url}>
              <span className="subscription-dot" style={{ backgroundColor: color }} />
              <div className="subscription-name">
                <strong title={name}>{name}</strong>
                <small>{new Date(updatedAt).toLocaleString('zh-CN', {
                  month: 'numeric', day: 'numeric', hour: '2-digit', minute: '2-digit',
                })} 更新</small>
                {syncError && <small className="subscription-warning" title={syncError}>更新失败，已保留缓存</small>}
              </div>
              <button
                className="settings-text-button"
                aria-label={`刷新${name}`}
                disabled={!!pending}
                onClick={() => void applyChange(url, () => subscriptions.sync(url), '已更新订阅')}
              >
                {pending === url ? '更新中…' : '刷新'}
              </button>
              <button
                className="settings-text-button"
                aria-label={`编辑${name}`}
                disabled={!!pending}
                onClick={() => showEditor({ editing: true, url, name, color })}
              >
                编辑
              </button>
              <button
                className="settings-switch"
                role="switch"
                aria-label={`显示${name}`}
                aria-checked={enabled}
                disabled={!!pending}
                onClick={() => void applyChange('toggle', () => subscriptions.update(url, { enabled: !enabled }), '')}
              >
                <span />
              </button>
            </div>
          ))}
        </section>
      )}
      {available.length > 0 && (
        <>
          <h3>Apple 节假日日历</h3>
          <section className="subscription-list" aria-label="Apple 节假日日历">
            {available.map((source) => (
              <div className="subscription-row" key={source.url}>
                <span className="subscription-dot" style={{ backgroundColor: source.color }} />
                <span className="subscription-name">{source.name}</span>
                <button
                  className="settings-text-button"
                  aria-label={`订阅${source.name}`}
                  disabled={!!pending}
                  onClick={() => void applyChange(source.url, () => subscriptions.add(source), `已添加${source.name}`)}
                >
                  {pending === source.url ? '正在读取…' : '＋ 订阅'}
                </button>
              </div>
            ))}
          </section>
        </>
      )}
      <p className="settings-footnote">只读订阅，无需登录 Apple 账户。节日名称和覆盖年份由订阅源提供。</p>
    </div>
  )
}
