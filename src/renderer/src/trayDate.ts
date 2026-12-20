import type { TrayStyle } from './preferences'

const weekdays = '日一二三四五六'
export const defaultClockFormat = 'YYYY-MM-DD HH:mm:ss'
const tokens = /YYYY|YY|MM|M|DD|D|dddd|ddd|HH|H|mm|m|ss|s/g

export function formatTrayDate(format: string, date: Date): string {
  const year = String(date.getFullYear())
  const month = String(date.getMonth() + 1)
  const day = String(date.getDate())
  const hour = String(date.getHours())
  const minute = String(date.getMinutes())
  const second = String(date.getSeconds())
  const weekday = weekdays[date.getDay()]
  const values: Record<string, string> = {
    YYYY: year, YY: year.slice(-2),
    MM: month.padStart(2, '0'), M: month,
    DD: day.padStart(2, '0'), D: day,
    dddd: '星期' + weekday, ddd: '周' + weekday,
    HH: hour.padStart(2, '0'), H: hour,
    mm: minute.padStart(2, '0'), m: minute,
    ss: second.padStart(2, '0'), s: second,
  }
  return (format.trim() || '日历 · YYYY-MM-DD').replace(
    tokens, token => values[token],
  )
}

// 原生线程计时，Windows 仅在显示文字变化时通知 WebView 重绘。
export function trayClockPattern(format: string, date: Date): string {
  const parts: Record<string, string> = {
    YYYY: '%Y', YY: '%y', MM: '%m', M: '%-m', DD: '%d', D: '%-d',
    HH: '%H', H: '%-H', mm: '%M', m: '%-M', ss: '%S', s: '%-S',
    ddd: formatTrayDate('ddd', date), dddd: formatTrayDate('dddd', date),
  }
  return (format.trim() || defaultClockFormat)
    .replaceAll('%', '%%').replace(tokens, token => parts[token])
}

function trayCanvas() {
  const canvas = document.createElement('canvas')
  canvas.width = canvas.height = 64
  const ctx = canvas.getContext('2d')!
  ctx.beginPath()
  ctx.roundRect(0, 0, 64, 64, 11)
  ctx.clip()
  ctx.fillStyle = '#fff'
  ctx.fillRect(0, 0, 64, 64)
  ctx.textAlign = 'center'
  ctx.textBaseline = 'middle'
  ctx.fillStyle = '#15161a'
  return ctx
}

export function trayClockLines(text: string): string[] {
  const limit = Math.max(5, Math.ceil(Math.sqrt(text.length * 1.5)))
  // 分行时优先保留连续的年月日数字和分隔符，超长的单行由画布缩放。
  return text.trim().split(/\s+/).flatMap(part => {
    const rows: string[] = []
    const pieces = part.match(/\d{1,4}[-./:]?|./gu) ?? []
    for (const piece of pieces) {
      const last = rows.length - 1
      if (last < 0 || rows[last].length + piece.length > limit) rows.push(piece)
      else rows[last] += piece
    }
    return rows
  })
}

export function trayClockPreview(text: string): string {
  const ctx = trayCanvas()
  const rows = trayClockLines(text)
  const height = 64 / rows.length
  if (rows.length > 1) {
    ctx.fillStyle = '#ce2441'
    ctx.fillRect(0, 0, 64, height)
  }
  rows.forEach((line, index) => {
    ctx.font = `bold ${Math.min(52, height * 0.95, 144 / line.length)}px Arial, "Microsoft YaHei", sans-serif`
    ctx.fillStyle = index === 0 && rows.length > 1 ? '#fff' : '#15161a'
    ctx.fillText(line, 32, (index + 0.54) * height, 59)
  })
  return ctx.canvas.toDataURL()
}

export function trayPreview(style: TrayStyle, date: Date): string {
  const day = String(date.getDate())
  if (style === 'original') {
    return new URL(`../../../src-tauri/icons/dates/${day}.png`, import.meta.url).href
  }

  const ctx = trayCanvas()
  if (style === 'monthDay') {
    // 托盘缩小到 16px 后，分两行比横排的 12/31 更清楚。
    ctx.fillStyle = '#ce2441'
    ctx.fillRect(0, 0, 64, 29)
    ctx.fillStyle = '#fff'
    ctx.font = 'bold 28px Arial, sans-serif'
    ctx.fillText(String(date.getMonth() + 1), 32, 16)
    ctx.fillStyle = '#15161a'
    ctx.font = 'bold 35px Arial, sans-serif'
    ctx.fillText(day, 32, 48)
  } else if (style === 'weekday') {
    ctx.font = 'bold 53px "Microsoft YaHei", "PingFang SC", sans-serif'
    if (date.getDay() === 0 || date.getDay() === 6) ctx.fillStyle = '#ce2441'
    ctx.fillText(weekdays[date.getDay()], 32, 34)
  } else {
    ctx.font = 'bold 51px Arial, sans-serif'
    ctx.fillText(day, 32, 34)
  }
  return ctx.canvas.toDataURL()
}
