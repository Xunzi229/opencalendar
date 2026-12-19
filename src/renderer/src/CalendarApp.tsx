import React, {
  useCallback,
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
} from 'react'
import { desktopApi, isTauriRuntime } from './api/desktop'
import { attachPopupAnimation } from './popupAnimation'
import { usePreferences } from './usePreferences'
import { holidaySync } from './holidaySync'
import type { AlmanacRecord } from '../../shared/almanac/types'
import type { ClockSnapshot } from '../../shared/clock/types'

import {
  text,
  holidayRangesByYear,
  weekDays,
  monthOptions,
  holidayOptions,
  classNames,
  formatDate,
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

export function CalendarApp(): React.ReactElement {
  const preferences = usePreferences()
  const yearMenuRef = useRef<HTMLDivElement | null>(null)
  const yearScrollAnchorRef = useRef<{ height: number; top: number } | null>(
    null,
  )
  const calendarWindowRef = useRef<HTMLElement | null>(null)
  const [holidayData, setHolidayData] = useState(() => holidaySync.read())
  const [calendar, setCalendar] = useState(
    () => calendarForDate(formatDate(new Date())),
  )
  const { todayKey, selectedDateKey, viewYear, viewMonth } = calendar
  const todayYear = Number(todayKey.slice(0, 4))
  const selectedIsToday = selectedDateKey === todayKey
  const [selectedHoliday, setSelectedHoliday] = useState<HolidayKey>('all')
  const [statusMessage, setStatusMessage] = useState('')
  const [yearMenuOpen, setYearMenuOpen] = useState(false)
  const [monthMenuOpen, setMonthMenuOpen] = useState(false)
  const [holidayMenuOpen, setHolidayMenuOpen] = useState(false)
  const [yearWindow, setYearWindow] = useState({
    start: todayYear - 10,
    end: todayYear + 10,
  })
  const [almanacRecord, setAlmanacRecord] = useState<AlmanacRecord | null>(null)
  const [almanacRevision, setAlmanacRevision] = useState(0)

  const closeMenus = useCallback((): void => {
    setYearMenuOpen(false)
    setMonthMenuOpen(false)
    setHolidayMenuOpen(false)
    yearScrollAnchorRef.current = null
  }, [])

  useEffect(() => {
    // Hiding the native window does not unmount React. Reset transient UI on
    // both edges, including recovery if a platform misses its hidden event.
    const unsubscribeHidden = desktopApi.onCalendarHidden(closeMenus)
    const unsubscribeShown = desktopApi.onCalendarShown(() => {
      closeMenus()
      calendarWindowRef.current?.parentElement?.scrollTo(0, 0)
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
    if (isTauriRuntime() && calendarWindowRef.current) {
      return attachPopupAnimation(calendarWindowRef.current)
    }
  }, [])

  const availableYears = useMemo(
    () => ({ ...holidayRangesByYear, ...holidayData.years }),
    [holidayData.years],
  )
  useEffect(() => {
    let active = true
    const check = () => {
      if (document.visibilityState === 'hidden') return
      void holidaySync.check().then((data) => {
        if (active) setHolidayData(data)
      })
    }
    check()
    document.addEventListener('visibilitychange', check)
    const unsubscribe = desktopApi.onCalendarShown(check)
    return () => {
      active = false
      document.removeEventListener('visibilitychange', check)
      unsubscribe()
    }
  }, [todayKey])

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
    () => buildMonthDays(viewYear, viewMonth, holidayMap, parseDate(todayKey)),
    [holidayMap, todayKey, viewMonth, viewYear],
  )
  const selected = useMemo(() => {
    const date = parseDate(selectedDateKey)
    return {
      year: date.getFullYear(),
      month: date.getMonth() + 1,
      day: date.getDate(),
      lunar: getLunarDate(date),
    }
  }, [selectedDateKey])
  const selectedHolidayMap = useMemo(() => {
    if (selected.year === viewYear) return holidayMap
    if (selected.year === todayYear) return todayMap
    return buildCalendarHolidayMap(selected.year, availableYears)
  }, [selected.year, viewYear, holidayMap, todayYear, todayMap, availableYears])
  const selectedSchedule = selectedHolidayMap[selectedDateKey]
  const selectedLunar = selected.lunar
  const selectedText =
    getDisplayText(selectedDateKey, selectedSchedule) ?? selectedLunar.label
  const sourceUrls = useMemo(() => {
    const urls = holidayData.years[viewYear]?.map((range) => range.sourceUrl)
    return [...new Set(urls)]
  }, [holidayData.years, viewYear])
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
    setCalendar(calendarForDate(today, selectedDate))
    setSelectedHoliday('all')
    setStatusMessage('')
  }

  useEffect(() => {
    let cancelled = false
    const syncClock = ({ dateKey }: ClockSnapshot) => {
      if (!cancelled) setCalendar((view) => syncCalendarDate(view, dateKey))
    }
    const unsubscribe = desktopApi.onClockChanged(syncClock)
    void desktopApi.getClockSnapshot().then(syncClock)
    const unsubscribeShown = desktopApi.onCalendarShown(({ dateKey }) => {
      jumpToDate(dateKey)
      setAlmanacRevision((revision) => revision + 1)
    })

    return () => {
      cancelled = true
      unsubscribe()
      unsubscribeShown()
    }
  }, [])

  useEffect(() => {
    let cancelled = false

    const unsubscribe = desktopApi.onAlmanacUpdated((record) => {
      if (record === null) {
        cancelled = true
        setAlmanacRecord(null)
        setAlmanacRevision((revision) => revision + 1)
      } else if (record.date === selectedDateKey) {
        // A pushed fresh record must not be overwritten by an older cache response.
        cancelled = true
        setAlmanacRecord(record)
      }
    })

    setAlmanacRecord((current) => current?.date === selectedDateKey ? current : null)
    void desktopApi
      .getAlmanac(selectedDateKey)
      .then((result) => {
        if (!cancelled) {
          setAlmanacRecord(result.record)
        }
      })
      .catch(() => {
        if (!cancelled) setAlmanacRecord(null)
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
    const range = getHolidayRange(year, key, availableYears[year])

    if (!range) {
      return false
    }

    setCalendar(calendarForDate(todayKey, range.startDate))
    setStatusMessage(`${range.name}: ${range.startDate} - ${range.endDate}`)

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
    setYearMenuOpen(false)

    if (selectedHoliday !== 'all' && !jumpToHoliday(year, selectedHoliday)) {
      setStatusMessage(text.noHolidayData)
    }
  }

  function changeMonthValue(month: number): void {
    setCalendar({ ...calendar, viewMonth: month })
    setMonthMenuOpen(false)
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
    setHolidayMenuOpen(false)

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
    setCalendar({ ...calendar, viewYear: next.year, viewMonth: next.month })
    setSelectedHoliday('all')
    setStatusMessage('')
  }

  return (
    <main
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
            className="toolbar-start"
            onClick={(event) => event.stopPropagation()}
          >
            <div className="picker holiday-picker">
              <button
                aria-expanded={holidayMenuOpen}
                aria-label={text.allHolidays}
                className="control picker-button holiday-control"
                onClick={() => {
                  setHolidayMenuOpen((open) => !open)
                  setYearMenuOpen(false)
                  setMonthMenuOpen(false)
                }}
              >
                <span>
                  {holidayOptions.find(
                    (option) => option.key === selectedHoliday,
                  )?.label ?? text.allHolidays}
                </span>
                <span className="select-caret" aria-hidden="true" />
              </button>
              {holidayMenuOpen && (
                <div className="picker-menu holiday-menu">
                  {holidayOptions.map((option) => {
                    const disabled =
                      option.key !== 'all' &&
                      !getHolidayRange(
                        viewYear,
                        option.key,
                        availableYears[viewYear],
                      )

                    return (
                      <button
                        key={option.key}
                        className={classNames(
                          'picker-option',
                          option.key === selectedHoliday && 'is-active',
                        )}
                        disabled={disabled}
                        onClick={() => {
                          if (!disabled) {
                            changeHoliday(option.key)
                          }
                        }}
                      >
                        {option.label}
                      </button>
                    )
                  })}
                </div>
              )}
            </div>
          </div>

          <div
            className="toolbar-center"
            onClick={(event) => event.stopPropagation()}
          >
            <div className="year-picker">
              <button
                aria-expanded={yearMenuOpen}
                aria-label={text.year}
                className="control year-picker-button"
                onClick={() => {
                  if (!yearMenuOpen) ensureYearVisible(viewYear)
                  setYearMenuOpen((open) => !open)
                  setMonthMenuOpen(false)
                  setHolidayMenuOpen(false)
                }}
              >
                <span>
                  {viewYear}
                  {text.year}
                </span>
                <span className="select-caret" aria-hidden="true" />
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
            <button
              className="arrow-button"
              aria-label={text.previousMonth}
              onClick={() => changeMonth(-1)}
            >
              <span className="chevron chevron-left" aria-hidden="true" />
            </button>
            <div className="picker">
              <button
                aria-expanded={monthMenuOpen}
                aria-label={text.month}
                className="control picker-button control-month"
                onClick={() => {
                  setMonthMenuOpen((open) => !open)
                  setYearMenuOpen(false)
                  setHolidayMenuOpen(false)
                }}
              >
                <span>
                  {viewMonth}
                  {text.month}
                </span>
                <span className="select-caret" aria-hidden="true" />
              </button>
              {monthMenuOpen && (
                <div className="picker-menu month-menu">
                  {monthOptions.map((month) => (
                    <button
                      key={month}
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
            <button
              className="arrow-button"
              aria-label={text.nextMonth}
              onClick={() => changeMonth(1)}
            >
              <span className="chevron" aria-hidden="true" />
            </button>
          </div>

          <button className="today-button" onClick={() => jumpToDate(todayKey)}>
            {text.today}
          </button>
        </header>

        {statusMessage && <div className="status-strip">{statusMessage}</div>}

        <div className="calendar-body">
          <div className="week-grid">
            {weekDays.map((day, index) => (
              <div
                key={day}
                className={classNames('week-day', index > 4 && 'weekend')}
              >
                周{day}
              </div>
            ))}
          </div>

          <div className="month-grid">
            {days.map((day) => {
              const isSelected = day.key === selectedDateKey

              return (
                <button
                  key={day.key}
                  aria-label={`${day.key} ${day.lunar}${day.badge ? ` ${badgeText(day.badge)}` : ''}`}
                  aria-pressed={isSelected}
                  aria-current={day.isToday ? 'date' : undefined}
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
                  {preferences.showBadges && day.badge && (
                    <span className={`day-badge badge-${day.badge}`}>
                      {badgeText(day.badge)}
                    </span>
                  )}
                  <span className="day-number">{day.day}</span>
                  {preferences.showLunar && (
                    <span className="lunar-text">{day.lunar}</span>
                  )}
                </button>
              )
            })}
          </div>
        </div>

        <footer className="detail-panel">
          <div className="selection-summary">
            <span>
              {selected.year}年{selected.month}月{selected.day}日{' '}
              <span className="summary-lunar">
                {selectedLunar.month}
                {selectedLunar.day}
              </span>
            </span>
            <span className="summary-festival">
              {selectedSchedule?.kind === 'holiday'
                ? `${selectedSchedule.name} · 放假`
                : selectedSchedule?.kind === 'workday'
                  ? '调休补班'
                  : selectedText !== selectedLunar.label
                    ? selectedText
                    : availableYears[selected.year]?.length
                      ? '无特别放假或调休安排'
                      : '放假安排待公布 / 暂未收录'}
            </span>
          </div>
          {almanacRecord && (
            <>
              <div className="festival-links">
                <span>{selectedText}</span>
              </div>

              <article className="almanac-card">
                <div className="lunar-summary">
                  <strong>
                    {almanacRecord.lunarMonthLabel || selectedLunar.month}{' '}
                    {almanacRecord.lunarDayLabel || selectedLunar.day}
                  </strong>
                  <span>
                    {almanacRecord.ganzhiYear || `${selected.year}${text.year}`}{' '}
                    {almanacRecord.zodiac || ''}
                  </span>
                </div>

                <div className="almanac-lines">
                  <p>
                    <span className="almanac-tag tag-good">
                      {text.suitable}
                    </span>
                    {almanacRecord.good}
                  </p>
                  <p>
                    <span className="almanac-tag tag-bad">{text.avoid}</span>
                    {almanacRecord.bad}
                  </p>
                </div>
              </article>
            </>
          )}
          <div className="countdown-line" aria-label="以今天为基准的假期倒计时">
            <span className="countdown-dot" aria-hidden="true" />
            {countdown ? (
              <>
                {countdown.days === 0 ? (
                  `${countdown.name} · 今天是假期`
                ) : (
                  <>
                    {text.distance} {countdown.name} {text.remains}{' '}
                    <strong>{countdown.days}</strong> {text.days}
                  </>
                )}
              </>
            ) : (
              '暂无后续假期安排'
            )}
          </div>
          <details className="holiday-source">
            <summary>数据来源</summary>
            <p>
              {holidayData.years[viewYear]
                ? '节假日数据：lanceliao/china-holiday-calender（第三方整理）'
                : availableYears[viewYear]
                  ? '节假日数据：内置放假安排'
                  : '当前年份暂无放假安排'}
            </p>
            {holidayData.checkedAt && (
              <p>
                检查时间：
                {new Date(holidayData.checkedAt).toLocaleDateString('zh-CN')}
              </p>
            )}
            {holidayData.status === 'offline' && (
              <p>本次检查失败，明天打开日历时会自动重试。</p>
            )}
            {!holidayData.persisted && (
              <p>无法保存检查记录，重启后可能重新联网。</p>
            )}
            {sourceUrls.map((url) => (
              <p key={url}>
                通知原文：<span className="source-url">{url}</span>
              </p>
            ))}
          </details>
        </footer>
      </section>
    </main>
  )
}
