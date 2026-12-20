import React, {
  useCallback,
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
} from 'react'
import { desktopApi, isTauriRuntime, supportsTrayAppearance } from './api/desktop'
import { attachPopupAnimation } from './popupAnimation'
import { DayLabel } from './DayLabel'
import { useHolidayData, usePreferences, useTrayForeground } from './usePreferences'
import { useUpdate } from './useUpdate'
import { formatTrayDate, trayClockPattern, trayPresetText, trayPreview } from './trayDate'
import type { HolidaySnapshot } from './holidaySync'
import { subscriptionGroups, subscriptionMonth } from './subscriptions'
import { subscriptions, useSubscriptions } from './useSubscriptions'
import type { AlmanacRecord } from '../../shared/almanac/types'
import type { ClockSnapshot } from '../../shared/clock/types'

import {
  text,
  calendarClock,
  weekDaysFor,
  monthOptions,
  holidayOptions,
  classNames,
  formatHolidayRange,
  parseDate,
  calendarForDate,
  syncCalendarDate,
  addMonths,
  buildCalendarHolidayMap,
  getHolidayRange,
  getDisplayText,
  buildMonthDays,
  getCountdown,
  badgeText,
  buildYearWindow,
  getLunarDate,
} from './calendar'
import type { HolidayKey } from './calendar'

type Menu = 'year' | 'month' | 'holiday' | 'subscriptions'

const daySteps: Record<string, number> = {
  ArrowLeft: -1,
  ArrowRight: 1,
  ArrowUp: -7,
  ArrowDown: 7,
}

export function CalendarApp(): React.ReactElement {
  const preferences = usePreferences()
  const { timeZone, holidaysEnabled } = preferences
  const sources = useSubscriptions()
  const yearMenuRef = useRef<HTMLDivElement | null>(null)
  const yearScrollAnchorRef = useRef<{ height: number; top: number } | null>(
    null,
  )
  const calendarShellRef = useRef<HTMLElement | null>(null)
  const calendarWindowRef = useRef<HTMLElement | null>(null)
  const holidaySource = useHolidayData(holidaysEnabled)
  const [syncedHolidays, setSyncedHolidays] = useState<HolidaySnapshot>()
  const holidayData = holidaySource && (syncedHolidays ?? holidaySource.holidaySync.read())
  const [clock, setClock] = useState(() => calendarClock(new Date(), timeZone))
  const { offsetMinutes } = clock
  const [calendar, setCalendar] = useState(
    () => calendarForDate(clock.dateKey),
  )
  const { todayKey, selectedDateKey, viewYear, viewMonth } = calendar
  const { available } = useUpdate(preferences.autoCheckUpdates && isTauriRuntime() ? todayKey : undefined)
  const todayYear = Number(todayKey.slice(0, 4))
  const selectedIsToday = selectedDateKey === todayKey
  const [selectedHoliday, setSelectedHoliday] = useState<HolidayKey>('all')
  const [statusMessage, setStatusMessage] = useState('')
  const [menu, setMenu] = useState<Menu | null>(null)
  const [focusedDay, setFocusedDay] = useState<string>()
  const yearMenuOpen = menu === 'year'
  const [yearWindow, setYearWindow] = useState({
    start: todayYear - 10,
    end: todayYear + 10,
  })
  const [loadedAlmanac, setLoadedAlmanac] = useState<AlmanacRecord | null>(null)
  const almanacRecord = loadedAlmanac?.date === selectedDateKey ? loadedAlmanac : null
  const [almanacRevision, setAlmanacRevision] = useState(0)

  const { trayStyle, trayFormat, trayClock, trayClockFormat, trayBackground, trayForeground } = preferences
  const ink = useTrayForeground(trayBackground, trayForeground)
  const customTray = useRef(false)
  useEffect(() => {
    if (!isTauriRuntime()) return
    // 默认图标由原生端随日期更新，仅从自定义切回时需要主动恢复。
    const custom = offsetMinutes !== undefined ||
      (supportsTrayAppearance && (trayClock || trayStyle !== 'original' || !!trayFormat))
    if (!custom && !customTray.current) return
    customTray.current = custom
    const date = parseDate(todayKey)
    const pattern = trayClock ? trayClockPattern(trayClockFormat, date) : null
    const failed = () => {
      setStatusMessage('托盘图标更新失败，请在个性化设置中重试。')
    }
    if (!supportsTrayAppearance) {
      void desktopApi.setTrayAppearance(null, formatTrayDate('', date), null, offsetMinutes).catch(failed)
      return
    }
    const tooltip = formatTrayDate(trayFormat, new Date(), offsetMinutes)
    if (navigator.userAgent.includes('Macintosh')) {
      const preset = trayStyle === 'original' ? null : trayPresetText(trayStyle, date)
      void desktopApi.setTrayAppearance(null, tooltip, pattern ?? preset, offsetMinutes).catch(failed)
      return
    }
    const icon = trayStyle === 'original' ? null : trayPreview(trayStyle, date, undefined, ink)
    void desktopApi.setTrayAppearance(icon, tooltip, pattern, offsetMinutes).catch(failed)
  }, [todayKey, offsetMinutes, trayStyle, trayFormat, trayClock, trayClockFormat, ink])

  const closeMenus = useCallback((): void => {
    setMenu(null)
    yearScrollAnchorRef.current = null
  }, [])

  function toggleMenu(next: Menu): void {
    if (next === 'year' && !yearMenuOpen) ensureYearVisible(viewYear)
    setMenu(menu === next ? null : next)
  }

  function openSettings(subscriptions: boolean): void {
    closeMenus()
    void desktopApi.openSettings(subscriptions).catch(() => {
      setStatusMessage('无法打开设置，请从托盘菜单重试。')
    })
  }

  useEffect(() => {
    // Hiding the native window does not unmount React. Reset transient UI on
    // both edges, including recovery if a platform misses its hidden event.
    const unsubscribeHidden = desktopApi.onCalendarHidden(closeMenus)
    const unsubscribeShown = desktopApi.onCalendarShown(() => {
      closeMenus()
      calendarShellRef.current?.scrollTo(0, 0)
    })
    const onVisibilityChange = (): void => {
      if (document.visibilityState === 'hidden') closeMenus()
    }
    window.addEventListener('blur', closeMenus)
    document.addEventListener('visibilitychange', onVisibilityChange)
    return () => {
      unsubscribeHidden()
      unsubscribeShown()
      window.removeEventListener('blur', closeMenus)
      document.removeEventListener('visibilitychange', onVisibilityChange)
    }
  }, [closeMenus])

  useEffect(() => {
    if (isTauriRuntime() && calendarShellRef.current) {
      return attachPopupAnimation(calendarShellRef.current)
    }
  }, [])

  const availableYears = useMemo(
    () => ({ ...holidaySource?.holidayRangesByYear, ...holidayData?.years }),
    [holidaySource, holidayData?.years],
  )
  useEffect(() => {
    let active = true
    const syncHolidays = () => {
      if (!holidaySource || !navigator.onLine) return
      void holidaySource.holidaySync.check().then((data) => {
        if (active) setSyncedHolidays(data)
      })
    }
    const check = () => {
      if (document.visibilityState === 'hidden') return
      subscriptions.reload()
      void subscriptions.check()
      syncHolidays()
    }
    check()
    window.addEventListener('online', syncHolidays)
    document.addEventListener('visibilitychange', check)
    const unsubscribe = desktopApi.onCalendarShown(check)
    return () => {
      active = false
      window.removeEventListener('online', syncHolidays)
      document.removeEventListener('visibilitychange', check)
      unsubscribe()
    }
  }, [todayKey, holidaySource])

  const todayMap = useMemo(
    () => buildCalendarHolidayMap(todayYear, availableYears),
    [todayYear, availableYears],
  )
  const countdown = useMemo(
    () => getCountdown(parseDate(todayKey), todayMap),
    [todayKey, todayMap],
  )
  const holidayMap = useMemo(
    () =>
      viewYear === todayYear
        ? todayMap
        : buildCalendarHolidayMap(viewYear, availableYears),
    [viewYear, todayYear, todayMap, availableYears],
  )
  const days = useMemo(
    () => buildMonthDays(viewYear, viewMonth, holidayMap, parseDate(todayKey), preferences.weekStart),
    [holidayMap, todayKey, viewMonth, viewYear, preferences.weekStart],
  )
  // 空月份也给订阅圆点留出位置，避免切月时整窗跟着变高或变矮。
  const hasEnabledSubscriptions = sources.some((item) => item.enabled)
  const { month: monthEvents, byDate } = useMemo(
    () => subscriptionMonth(sources, days),
    [sources, days],
  )
  const selectedGroups = useMemo(
    () => subscriptionGroups(sources, selectedDateKey),
    [sources, selectedDateKey],
  )
  const selected = useMemo(() => {
    const date = parseDate(selectedDateKey)
    return {
      year: date.getFullYear(),
      month: date.getMonth() + 1,
      day: date.getDate(),
      weekday: weekDaysFor()[date.getDay()],
      lunar: getLunarDate(date),
    }
  }, [selectedDateKey])
  const tabDay = focusedDay ?? (
    selected.year === viewYear && selected.month === viewMonth
      ? selectedDateKey
      : days.find((day) => day.isCurrentMonth)?.key
  )
  const selectedHolidayMap = useMemo(() => {
    if (selected.year === viewYear) return holidayMap
    if (selected.year === todayYear) return todayMap
    return buildCalendarHolidayMap(selected.year, availableYears)
  }, [selected.year, viewYear, holidayMap, todayYear, todayMap, availableYears])
  const selectedSchedule = selectedHolidayMap[selectedDateKey]
  const missingSchedule = holidaySource && !availableYears[selected.year]?.length && !selectedSchedule
  const selectedLunar = selected.lunar
  const selectedText = getDisplayText(selectedDateKey, selectedSchedule)
  const occasion = selectedSchedule?.kind === 'holiday'
    ? `${selectedSchedule.name} · 放假`
    : selectedSchedule?.kind === 'workday' ? '调休补班' : selectedText
  const sourceUrls = useMemo(() => {
    const urls = availableYears[viewYear]?.map((range) => range.sourceUrl)
    return [...new Set(urls)]
  }, [availableYears, viewYear])
  const visibleYears = useMemo(
    () => buildYearWindow(yearWindow.start, yearWindow.end),
    [yearWindow],
  )

  useLayoutEffect(() => {
    if (!yearMenuOpen) return
    const menu = yearMenuRef.current
    const selected = menu?.querySelector<HTMLElement>('[aria-pressed="true"]')
    if (menu && selected) {
      // Open at the viewed year, with older years above it ready to scroll into.
      menu.scrollTop =
        selected.offsetTop - (menu.clientHeight - selected.offsetHeight) / 2
    }
  }, [yearMenuOpen])

  useLayoutEffect(() => {
    const menu = yearMenuRef.current
    const anchor = yearScrollAnchorRef.current
    yearScrollAnchorRef.current = null
    if (menu && anchor) {
      // React prepends older years; preserve the same visible year under the pointer.
      menu.scrollTop = anchor.top + menu.scrollHeight - anchor.height
    }
  }, [yearWindow.start])

  function jumpToDate(today: string, selectedDate?: string): void {
    closeMenus()
    setCalendar(calendarForDate(today, selectedDate))
    setSelectedHoliday('all')
    setStatusMessage('')
  }

  useEffect(() => {
    let cancelled = false
    const syncClock = (snapshot: ClockSnapshot, shown = false) => {
      if (cancelled) return
      const next = timeZone
        ? calendarClock(new Date(snapshot.iso), timeZone)
        : { dateKey: snapshot.dateKey, offsetMinutes: undefined }
      setClock(previous => previous.dateKey === next.dateKey && previous.offsetMinutes === next.offsetMinutes
        ? previous : next)
      if (shown) jumpToDate(next.dateKey)
      else setCalendar(view => syncCalendarDate(view, next.dateKey))
    }
    const unsubscribe = desktopApi.onClockChanged(syncClock)
    void desktopApi.getClockSnapshot().then(syncClock)
    const unsubscribeShown = desktopApi.onCalendarShown(snapshot => {
      syncClock(snapshot, true)
      setAlmanacRevision((revision) => revision + 1)
    })

    return () => {
      cancelled = true
      unsubscribe()
      unsubscribeShown()
    }
  }, [timeZone])

  useEffect(() => {
    if (!holidaysEnabled && selectedHoliday !== 'all') {
      setSelectedHoliday('all')
      setStatusMessage('')
    }
  }, [holidaysEnabled, selectedHoliday])

  useEffect(() => {
    let cancelled = false

    const unsubscribe = desktopApi.onAlmanacUpdated((record) => {
      if (record === null) {
        cancelled = true
        setLoadedAlmanac(null)
        setAlmanacRevision((revision) => revision + 1)
      } else if (record.date === selectedDateKey) {
        // A pushed fresh record must not be overwritten by an older cache response.
        cancelled = true
        setLoadedAlmanac(record)
      }
    })

    void desktopApi
      .getAlmanac(selectedDateKey)
      .then((result) => {
        if (!cancelled) {
          setLoadedAlmanac(result.record)
        }
      })
      .catch(() => {
        if (!cancelled) setLoadedAlmanac(null)
      })

    return () => {
      cancelled = true
      unsubscribe()
    }
  }, [selectedDateKey, selectedIsToday, almanacRevision])

  useEffect(() => {
    const preventContextMenu = (event: MouseEvent): void => {
      event.preventDefault()
    }

    document.addEventListener('contextmenu', preventContextMenu)

    return () => {
      document.removeEventListener('contextmenu', preventContextMenu)
    }
  }, [])

  useEffect(() => {
    const target = calendarWindowRef.current

    if (!target) {
      return
    }

    let previousSize = ''
    const reportSize = (): void => {
      const rect = target.getBoundingClientRect()
      const size = {
        // 内容出现纵向滚动条时，窗口宽度仍应包含滚动条。
        width: window.innerWidth,
        height: Math.ceil(rect.height),
      }
      const sizeKey = `${size.width}:${size.height}`
      if (sizeKey === previousSize) return
      previousSize = sizeKey
      void desktopApi.reportCalendarSize(size).catch(() => {
        previousSize = ''
      })
    }

    const observer = new ResizeObserver(() => {
      reportSize()
    })

    observer.observe(target)
    reportSize()

    return () => {
      observer.disconnect()
    }
  }, [])

  function jumpToHoliday(year: number, key: HolidayKey): boolean {
    const range = getHolidayRange(key, availableYears[year])

    if (!range) {
      return false
    }

    setCalendar(calendarForDate(todayKey, range.startDate))
    setStatusMessage(`${range.name} · ${formatHolidayRange(range.startDate, range.endDate)}`)

    return true
  }

  function ensureYearVisible(year: number): void {
    setYearWindow((current) => ({
      start: Math.min(current.start, year - 10),
      end: Math.max(current.end, year + 10),
    }))
  }

  function changeYear(year: number): void {
    setCalendar({ ...calendar, viewYear: year })
    closeMenus()

    if (selectedHoliday !== 'all' && !jumpToHoliday(year, selectedHoliday)) {
      setStatusMessage(text.noHolidayData)
    }
  }

  function changeMonthValue(month: number): void {
    setCalendar({ ...calendar, viewMonth: month })
    closeMenus()
    setSelectedHoliday('all')
    setStatusMessage('')
  }

  function handleYearScroll(event: React.UIEvent<HTMLDivElement>): void {
    const target = event.currentTarget
    const nearTop = target.scrollTop < 24
    const nearBottom =
      target.scrollHeight - target.scrollTop - target.clientHeight < 24

    if (nearTop && !yearScrollAnchorRef.current) {
      yearScrollAnchorRef.current = {
        height: target.scrollHeight,
        top: target.scrollTop,
      }
      setYearWindow((current) => ({ ...current, start: current.start - 10 }))
    }

    if (nearBottom) {
      setYearWindow((current) => ({ ...current, end: current.end + 10 }))
    }
  }

  function changeHoliday(key: HolidayKey): void {
    setSelectedHoliday(key)
    closeMenus()

    if (key === 'all') {
      setStatusMessage('')
      return
    }

    if (!jumpToHoliday(viewYear, key)) {
      setStatusMessage(text.noHolidayData)
    }
  }

  function changeMonth(delta: number): void {
    const next = addMonths(viewYear, viewMonth, delta)
    closeMenus()
    setCalendar({ ...calendar, viewYear: next.year, viewMonth: next.month })
    setSelectedHoliday('all')
    setStatusMessage('')
  }

  function moveDayFocus(event: React.KeyboardEvent<HTMLButtonElement>, index: number): void {
    const step = daySteps[event.key]
    if (!step) return
    event.preventDefault()
    // 移动焦点不选日，确认后再读取黄历。
    const grid = event.currentTarget.parentElement
    grid?.querySelectorAll('button')[index + step]?.focus()
  }

  return (
    <main
      ref={calendarShellRef}
      className="app-shell"
      onKeyDown={(event) => {
        if (event.key === 'Escape') {
          closeMenus()
        }
      }}
      onClick={closeMenus}
    >
      <section ref={calendarWindowRef} className="calendar-window">
        <header className="toolbar" aria-label="日历导航">
          <div
            className="month-title"
            onClick={(event) => event.stopPropagation()}
          >
            <div className="year-picker">
              <button
                aria-expanded={yearMenuOpen}
                className="control year-picker-button"
                onClick={() => toggleMenu('year')}
              >
                <span>
                  {viewYear}
                  {text.year}
                </span>
              </button>
              {yearMenuOpen && (
                <div
                  ref={yearMenuRef}
                  className="year-menu"
                  onScroll={handleYearScroll}
                >
                  {visibleYears.map((year) => (
                    <button
                      key={year}
                      aria-pressed={year === viewYear}
                      className={classNames(
                        'year-option',
                        year === viewYear && 'is-active',
                      )}
                      onClick={() => changeYear(year)}
                    >
                      {year}
                      {text.year}
                    </button>
                  ))}
                </div>
              )}
            </div>
            <div className="picker">
              <button
                aria-expanded={menu === 'month'}
                className="control picker-button control-month"
                onClick={() => toggleMenu('month')}
              >
                <span>
                  {viewMonth}
                  {text.month}
                </span>
                <span className="select-caret" aria-hidden="true" />
              </button>
              {menu === 'month' && (
                <div className="picker-menu month-menu">
                  {monthOptions.map((month) => (
                    <button
                      key={month}
                      aria-pressed={month === viewMonth}
                      className={classNames(
                        'picker-option',
                        month === viewMonth && 'is-active',
                      )}
                      onClick={() => changeMonthValue(month)}
                    >
                      {month}
                      {text.month}
                    </button>
                  ))}
                </div>
              )}
            </div>
          </div>
          <div className="month-navigation">
            <button
              className="arrow-button"
              aria-label={text.previousMonth}
              onClick={() => changeMonth(-1)}
            >
              <span className="chevron chevron-left" aria-hidden="true" />
            </button>
            <button className="today-button" onClick={() => jumpToDate(todayKey)}>
              {text.today}
            </button>
            <button
              className="arrow-button"
              aria-label={text.nextMonth}
              onClick={() => changeMonth(1)}
            >
              <span className="chevron" aria-hidden="true" />
            </button>
          </div>
          <button
            className="calendar-settings"
            data-update={available || undefined}
            aria-label={available ? '设置，有新版本' : text.settingsTitle}
            title={available ? `设置 · 发现新版本 ${available}` : text.settingsTitle}
            onClick={() => openSettings(false)}
          >
            <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.75" strokeLinejoin="round" aria-hidden="true">
              <circle cx="12" cy="12" r="3.5" />
              <path d="m10 2-.6 2.5-2.1 1.2-2.5-.6-2 3.5 1.8 1.9v3L2.8 15.4l2 3.5 2.5-.6 2.1 1.2.6 2.5h4l.6-2.5 2.1-1.2 2.5.6 2-3.5-1.8-1.9v-3l1.8-1.9-2-3.5-2.5.6-2.1-1.2L14 2Z" />
            </svg>
          </button>
        </header>

        {statusMessage && <div className="status-strip">{statusMessage}</div>}

        <div className="calendar-body">
          <div className="week-grid">
            {weekDaysFor(preferences.weekStart).map(day => (
              <div
                key={day}
                className={classNames('week-day', (day === '日' || day === '六') && 'weekend')}
              >
                周{day}
              </div>
            ))}
          </div>

          <div
            className={classNames('month-grid', hasEnabledSubscriptions && 'has-subscriptions')}
            role="group"
            aria-label="月历，使用方向键移动，按回车选择日期"
          >
            {days.map((day, index) => {
              const isSelected = day.key === selectedDateKey
              const events = byDate.get(day.key)
              const titles = events?.map((event) => `${event.title}（${event.name}）`).join('、')

              return (
                <button
                  key={day.key}
                  aria-label={[
                    day.key,
                    preferences.showLunar && day.lunar,
                    preferences.showBadges && day.badge && badgeText(day.badge),
                    titles,
                  ].filter(Boolean).join(' ')}
                  title={titles}
                  aria-pressed={isSelected}
                  aria-current={day.isToday ? 'date' : undefined}
                  tabIndex={day.key === tabDay ? 0 : -1}
                  onFocus={() => setFocusedDay(day.key)}
                  onBlur={() => setFocusedDay(undefined)}
                  onKeyDown={(event) => moveDayFocus(event, index)}
                  className={classNames(
                    'day-cell',
                    day.isToday && 'is-today',
                    day.kind === 'muted' && 'is-muted',
                    day.kind === 'holiday' && 'is-holiday',
                    day.kind === 'workday' && 'is-workday',
                    isSelected && 'is-selected',
                  )}
                  onClick={() => jumpToDate(todayKey, day.key)}
                >
                  <DayLabel day={day} preferences={preferences} />
                  {events && (
                    <span className="day-dots" aria-hidden="true">
                      {[...new Set(events.map((event) => event.color))].map((color) => (
                        <span key={color} className="subscription-dot" style={{ backgroundColor: color }} />
                      ))}
                    </span>
                  )}
                </button>
              )
            })}
          </div>
        </div>

        <section className="detail-panel" aria-label="日期详情">
          <div className="selection-summary">
            <time dateTime={selectedDateKey}>
              {selected.year !== viewYear && `${selected.year}年`}
              {selected.month}月{selected.day}日
            </time>
            <span className="summary-weekday">{selectedIsToday ? '今天 · ' : ''}周{selected.weekday}</span>
            <span className="summary-lunar">
              <svg width="14" height="14" viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinejoin="round" aria-hidden="true">
                <path d="M17.2 12.3A7.7 7.7 0 0 1 7.7 2.8a7.7 7.7 0 1 0 9.5 9.5Z" />
              </svg>
              {almanacRecord?.lunarMonthLabel || selectedLunar.month}
              {almanacRecord?.lunarDayLabel || selectedLunar.day}
            </span>
          </div>
          {(occasion || missingSchedule || almanacRecord) && (
            <div className="summary-festival">
              {occasion && <strong>{occasion}</strong>}
              {missingSchedule && <span>放假安排尚未收录</span>}
              {almanacRecord && <span>{almanacRecord.ganzhiYear} {almanacRecord.zodiac}</span>}
            </div>
          )}
          {selectedGroups.length > 0 && (
            <section className="subscription-details" aria-label="当天订阅节日">
              {selectedGroups.map(({ url, name, color, events }) => (
                <div className="subscription-event" key={url}>
                  <span className="subscription-dot" style={{ backgroundColor: color }} />
                  <span>
                    {events.map(({ title, startDate, endDate }, index) => (
                      <React.Fragment key={index}>
                        {index > 0 && '、'}{title}
                        {startDate !== endDate && (
                          <small> · {formatHolidayRange(startDate, endDate)}</small>
                        )}
                      </React.Fragment>
                    ))}
                  </span>
                  <small>{name}</small>
                </div>
              ))}
            </section>
          )}
          {almanacRecord && (
            <article className="almanac-lines">
              <p><span className="almanac-tag tag-good">{text.suitable}</span>{almanacRecord.good}</p>
              <p><span className="almanac-tag tag-bad">{text.avoid}</span>{almanacRecord.bad}</p>
            </article>
          )}
          {holidaySource && <div className="countdown-line" aria-label="以今天为基准的假期倒计时">
            <svg width="14" height="14" viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
              <circle cx="10" cy="10" r="7.6" />
              <path d="M10 5.5V10l3 1.8" />
            </svg>
            {!countdown ? '暂无后续假期安排' : countdown.days === 0
              ? `${countdown.name} · 今天是假期`
              : <span>{text.distance} {countdown.name} {text.remains} <strong>{countdown.days}</strong> {text.days}</span>}
          </div>}
        </section>
        <footer className="calendar-footer">
          <div
            className="calendar-tools"
            onClick={(event) => event.stopPropagation()}
          >
            {holidaySource && <div className="picker holiday-picker">
              <button
                aria-expanded={menu === 'holiday'}
                className="control picker-button holiday-control"
                onClick={() => toggleMenu('holiday')}
              >
                <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
                  <path d="M5 21V4c5-4 9 4 15 0v10c-6 4-10-4-15 0" />
                </svg>
                <span>
                  {holidayOptions.find(
                    (option) => option.key === selectedHoliday,
                  )?.label ?? text.allHolidays}
                </span>
                <span className="select-caret" aria-hidden="true" />
              </button>
              {menu === 'holiday' && (
                <div className="picker-menu holiday-menu">
                  {holidayOptions.map((option) => {
                    const disabled =
                      option.key !== 'all' &&
                      !getHolidayRange(option.key, availableYears[viewYear])

                    return (
                      <button
                        key={option.key}
                        aria-pressed={option.key === selectedHoliday}
                        className={classNames(
                          'picker-option',
                          option.key === selectedHoliday && 'is-active',
                        )}
                        disabled={disabled}
                        onClick={() => changeHoliday(option.key)}
                      >
                        {option.label}
                      </button>
                    )
                  })}
                </div>
              )}
            </div>}
            <button
              className="control subscription-control"
              aria-expanded={sources.length ? menu === 'subscriptions' : undefined}
              onClick={() => sources.length ? toggleMenu('subscriptions') : openSettings(true)}
            >
              <svg width="16" height="16" viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" aria-hidden="true">
                <rect x="2.5" y="4" width="15" height="13.5" rx="2.5" />
                <path d="M6 2.5v3m8-3v3M3 8h14m-7 2.5v4m-2-2h4" />
              </svg>
              订阅
              {sources.length > 0 && <span className="select-caret" aria-hidden="true" />}
            </button>
            {menu === 'subscriptions' && (
              <section className="picker-menu subscription-menu" aria-label="本月订阅">
                <div className="subscription-heading">
                  <strong>{viewMonth} 月订阅 · {monthEvents.length} 项</strong>
                  <button className="control" onClick={() => openSettings(true)}>管理订阅</button>
                </div>
                {sources.some((item) => item.enabled && item.error) && (
                  <p>部分日历更新失败，正显示缓存。可在管理订阅中重试。</p>
                )}
                {!monthEvents.length && (
                  <p>{hasEnabledSubscriptions ? '本月没有订阅节日' : '所有订阅均已隐藏'}</p>
                )}
                {monthEvents.map(({ name, title, color, startDate, endDate, jumpDate }, index) => (
                  <button
                    key={index}
                    className="subscription-event"
                    title={`${formatHolidayRange(startDate, endDate)} · ${title} · ${name}`}
                    onClick={() => jumpToDate(todayKey, jumpDate)}
                  >
                    <time dateTime={jumpDate}>{Number(jumpDate.slice(-2))} 日</time>
                    <span className="subscription-dot" style={{ backgroundColor: color }} />
                    <span>{title}</span>
                    <small>{name}</small>
                  </button>
                ))}
              </section>
            )}
          </div>
          {holidaySource && holidayData && <details className="holiday-source">
            <summary>数据来源<span className="select-caret" aria-hidden="true" /></summary>
            <p>
              {holidayData.years[viewYear]
                ? '节假日数据：仓库放假配置'
                : availableYears[viewYear]
                  ? '节假日数据：内置放假安排'
                  : '当前年份暂无放假安排'}
            </p>
            {holidayData.checkedAt && (
              <p>
                检查时间：
                {new Date(holidayData.checkedAt).toLocaleDateString('zh-CN', { timeZone: timeZone || undefined })}
              </p>
            )}
            {holidayData.status === 'offline' && (
              <p>检查失败，{holidaySource.HOLIDAY_RETRY_MINUTES} 分钟后重新打开日历或恢复联网时会重试。</p>
            )}
            {!holidayData.persisted && (
              <p>无法保存检查记录，重启后可能重新联网。</p>
            )}
            {sourceUrls.map((url) => (
              <p key={url}>
                通知原文：<span className="source-url">{url}</span>
              </p>
            ))}
          </details>}
        </footer>
      </section>
    </main>
  )
}
