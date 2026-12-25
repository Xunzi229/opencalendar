import { badgeText, type CalendarDay } from './calendar'
import type { CalendarPreferences } from './preferences'

export function DayLabel({ day, preferences }: {
  day: CalendarDay
  preferences: CalendarPreferences
}) {
  return (
    <>
      {day.isToday && <span className="day-badge badge-today" aria-hidden="true">今</span>}
      {!day.isToday && preferences.showBadges && day.badge && (
        <span className={`day-badge badge-${day.badge}`}>
          {badgeText(day.badge)}
        </span>
      )}
      <span className="day-number">{day.day}</span>
      {preferences.showLunar && (
        <span className="lunar-text">{day.lunar}</span>
      )}
    </>
  )
}
