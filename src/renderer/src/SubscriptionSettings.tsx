import React, { useState } from 'react'
import { appleCalendars, subscriptionColors, type Subscription } from './subscriptions'
import { subscriptions, useSubscriptions } from './useSubscriptions'

type Draft = Pick<Subscription, 'name' | 'url' | 'color'> & { editing: boolean }

const iconPaths = {
  refresh: 'M16 8h5V3M21 8a9 9 0 1 0 0 8',
  edit: 'm14 5 5 5M4 15 16 3a1.5 1.5 0 0 1 2 0l3 3a1.5 1.5 0 0 1 0 2L9 20l-6 1Z',
  remove: 'M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0ZM8 12h8',
  check: 'm5 12 4 4L19 6',
}

function SubscriptionIcon({ name }: { name: keyof typeof iconPaths }) {
  return (
    <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor"
      strokeWidth="1.9" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
      <path d={iconPaths[name]} />
    </svg>
  )
}

export function SubscriptionSettings({
  onBusyChange,
  timeZone,
  removedPresets,
  onRemovedPresetsChange,
}: {
  onBusyChange: (busy: boolean) => void
  timeZone: string
  removedPresets: string[]
  onRemovedPresetsChange: (urls: string[]) => void
}): React.ReactElement {
  const items = useSubscriptions()
  const [draft, setDraft] = useState<Draft | null>(null)
  const [confirmRemove, setConfirmRemove] = useState(false)
  const [pending, setPending] = useState('')
  const [error, setError] = useState('')
  const [message, setMessage] = useState('')
  const presets = appleCalendars.filter(({ url }) => !items.some((item) => item.url === url))
  const available = presets.filter(({ url }) => !removedPresets.includes(url))
  const removed = presets.filter(({ url }) => removedPresets.includes(url))

  function showEditor(next: Draft | null, remove = false) {
    setDraft(next)
    setConfirmRemove(remove)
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
          if (confirmRemove) {
            void applyChange('remove', () => subscriptions.remove(url), '已取消订阅')
          } else if (editing) {
            void applyChange('save', () => subscriptions.update(url, { name: name.trim(), color }), '已保存更改')
          } else {
            void applyChange('add', () => subscriptions.add(draft), '已添加订阅')
          }
        }}
      >
        <h2>{confirmRemove ? '取消订阅' : editing ? '编辑订阅' : '通过链接订阅'}</h2>
        {confirmRemove ? (
          <div className="settings-group subscription-confirm">
            <strong>{items.find((item) => item.url === url)?.name}</strong>
            <p className="settings-hint">移除订阅及本机缓存？这不会影响来源日历。</p>
          </div>
        ) : (
          <div className="settings-group subscription-fields">
            {editing ? (
              <div className="settings-field">
                来源域名
                <span className="settings-hint">{new URL(url).hostname}</span>
              </div>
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
                placeholder={editing ? '请输入日历名称' : '可选，默认使用订阅源名称'}
                disabled={!!pending}
                onChange={(event) => setDraft({ ...draft, name: event.target.value })}
              />
            </label>
            <div className="settings-field">
              标记颜色
              <div className="subscription-colors" role="group" aria-label="日历颜色">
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
                  >
                    {color === option.value && <SubscriptionIcon name="check" />}
                  </button>
                ))}
              </div>
            </div>
          </div>
        )}
        {!editing && (
          <p className="settings-hint">仅导入 ICS 中的全天事件。链接和节日保存在本机，请使用可信来源。</p>
        )}
        {error && <p className="settings-feedback" data-status="error" role="alert">{error}</p>}
        {confirmRemove ? (
          <div className="subscription-actions">
            <button className="settings-button" type="button" disabled={!!pending} onClick={() => showEditor(draft)}>
              返回
            </button>
            <button type="submit" className="settings-button remove-subscription" disabled={!!pending}>
              确认移除
            </button>
          </div>
        ) : (
          <div className="subscription-actions">
            {editing && (
              <button
                type="button"
                className="settings-text-button remove-subscription"
                disabled={!!pending}
                onClick={() => showEditor(draft, true)}
              >
                取消订阅
              </button>
            )}
            <button type="button" className="settings-button" disabled={!!pending} onClick={() => showEditor(null)}>取消</button>
            <button type="submit" className="settings-button primary" disabled={!!pending || (editing ? !name.trim() : !url.trim())}>
              {editing ? '保存' : pending ? '正在读取…' : '订阅'}
            </button>
          </div>
        )}
      </form>
    )
  }

  return (
    <div className="subscription-settings" aria-busy={!!pending}>
      <div className="subscription-heading">
        <h2>{items.length ? '我的订阅' : 'Apple 节假日日历'}</h2>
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
      {error ? (
        <p className="settings-feedback" role="alert" data-status="error">{error}</p>
      ) : message ? (
        <p className="settings-feedback" role="status" data-status="success">{message}</p>
      ) : (
        <p className="settings-hint">已显示的日历每天自动更新，不影响法定休班和假期倒计时。</p>
      )}
      {items.length > 0 && (
        <section className="subscription-list settings-group" aria-label="我的订阅">
          {items.map(({ url, name, color, enabled, updatedAt, error: syncError }) => (
            <div className="subscription-row" key={url} data-enabled={enabled}>
              <span className="subscription-dot" style={{ backgroundColor: color }} />
              <div className="subscription-name">
                <strong title={name}>{name}</strong>
                <small>
                  {pending === url ? '更新中…'
                    : !enabled ? '已隐藏，暂停自动更新'
                    : new Date(updatedAt).toLocaleString('zh-CN', {
                        month: 'numeric', day: 'numeric', hour: '2-digit', minute: '2-digit', timeZone: timeZone || undefined,
                      }) + ' 更新'}
                </small>
                {syncError && <small className="subscription-warning" title={syncError}>更新失败，已保留缓存</small>}
              </div>
              <button
                className="settings-text-button"
                aria-label={`刷新${name}`}
                title={pending === url ? '更新中…' : '刷新'}
                disabled={!!pending}
                onClick={() => void applyChange(url, () => subscriptions.sync(url), '已更新订阅')}
              >
                <SubscriptionIcon name="refresh" />
                <span>刷新</span>
              </button>
              <button
                className="settings-text-button"
                aria-label={`编辑${name}`}
                title="编辑"
                disabled={!!pending}
                onClick={() => showEditor({ editing: true, url, name, color })}
              >
                <SubscriptionIcon name="edit" />
                <span>编辑</span>
              </button>
              <button
                className="settings-switch"
                role="switch"
                aria-label={`显示${name}`}
                aria-checked={enabled}
                title={enabled ? '隐藏并暂停自动更新' : '显示并恢复自动更新'}
                disabled={!!pending}
                onClick={() => void applyChange('toggle', () => subscriptions.update(url, { enabled: !enabled }), '')}
              >
                <span />
              </button>
            </div>
          ))}
        </section>
      )}
      {items.length > 0 && presets.length > 0 && <h3>Apple 节假日日历</h3>}
      {available.length > 0 && (
        <section className="subscription-list settings-group" aria-label="Apple 节假日日历">
          {available.map((source) => (
            <div className="subscription-row" key={source.url}>
              <span className="subscription-dot" style={{ backgroundColor: source.color }} />
              <span className="subscription-name">{source.name}</span>
              <button
                className="settings-text-button subscription-add"
                aria-label={`订阅${source.name}`}
                disabled={!!pending}
                onClick={() => void applyChange(source.url, () => subscriptions.add(source), `已添加${source.name}`)}
              >
                {pending === source.url ? '正在读取…' : '＋ 订阅'}
              </button>
              <button
                className="settings-text-button preset-remove"
                aria-label={`移除${source.name}预设`}
                title="从预设列表移除"
                disabled={!!pending}
                onClick={() => onRemovedPresetsChange([...removedPresets, source.url])}
              >
                <SubscriptionIcon name="remove" />
                <span>移除</span>
              </button>
            </div>
          ))}
        </section>
      )}
      {removed.length > 0 && (
        <details className="removed-presets">
          <summary>已移除的预设（{removed.length}）</summary>
          <section className="subscription-list settings-group" aria-label="已移除的预设">
            {removed.map(({ url, name }) => (
              <div className="subscription-row" key={url}>
                <span className="subscription-name">{name}</span>
                <button
                  className="settings-text-button"
                  aria-label={`恢复${name}预设`}
                  disabled={!!pending}
                  onClick={() => onRemovedPresetsChange(removedPresets.filter(item => item !== url))}
                >
                  恢复
                </button>
              </div>
            ))}
          </section>
        </details>
      )}
      <p className="settings-footnote">订阅只读，无需登录 Apple 账户。覆盖年份由订阅源提供。</p>
    </div>
  )
}
