import type { TrayStyle } from './preferences'

const weekdays = '日一二三四五六'
export const defaultClockFormat = 'YYYY-MM-DD HH:mm:ss'
const tokens = /YYYY|YY|MM|M|DD|D|dddd|ddd|HH|H|mm|m|ss|s/g

export function formatTrayDate(format: string, instant: Date, offsetMinutes = -instant.getTimezoneOffset()): string {
  const date = new Date(instant.getTime() + offsetMinutes * 60_000)
  const year = String(date.getUTCFullYear())
  const month = String(date.getUTCMonth() + 1)
  const day = String(date.getUTCDate())
  const hour = String(date.getUTCHours())
  const minute = String(date.getUTCMinutes())
  const second = String(date.getUTCSeconds())
  const weekday = weekdays[date.getUTCDay()]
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

export function isDarkColor(hex: string): boolean {
  const [r, g, b] = [1, 3, 5].map(i => {
    const channel = parseInt(hex.slice(i, i + 2), 16) / 255
    return channel <= 0.04045 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4
  })
  // 白字与 #15161a 在相对亮度约 0.196 的底色上对比度相同。
  return 0.2126 * r + 0.7152 * g + 0.0722 * b < 0.196
}

function trayCanvas(background = '#fff') {
  const canvas = document.createElement('canvas')
  canvas.width = canvas.height = 64
  const ctx = canvas.getContext('2d')!
  if (background) {
    ctx.beginPath()
    ctx.roundRect(0, 0, 64, 64, 11)
    ctx.clip()
    ctx.fillStyle = background
    ctx.fillRect(0, 0, 64, 64)
  }
  ctx.textAlign = 'center'
  ctx.textBaseline = 'middle'
  ctx.fillStyle = '#15161a'
  return ctx
}

export function trayClockPreview(text: string, background: string, foreground: string): string {
  const ctx = trayCanvas(background)
  ctx.font = 'bold 56px Arial, "Microsoft YaHei", sans-serif'
  ctx.fillStyle = foreground
  const metrics = ctx.measureText(text)
  // 长日期优先压缩宽度，避免在 16px 托盘里等比缩放成一条细线。
  ctx.translate(32, 32)
  ctx.scale(1, Math.min(1, Math.max(0.32, 2 * 62 / metrics.width)))
  ctx.fillText(text, 0, (metrics.actualBoundingBoxAscent - metrics.actualBoundingBoxDescent) / 2, 62)
  return ctx.canvas.toDataURL()
}

export function trayPresetText(style: Exclude<TrayStyle, 'original'>, date: Date): string {
  return formatTrayDate({ day: 'D', monthDay: 'M/D', weekday: 'ddd' }[style], date)
}

export function trayPreview(style: TrayStyle, date: Date, background?: string, foreground = '#15161a'): string {
  const day = String(date.getDate())
  if (style === 'original') {
    return new URL(`../../../src-tauri/icons/dates/${day}.png`, import.meta.url).href
  }
  if (background !== undefined) {
    const text = style === 'monthDay' ? formatTrayDate('M/D', date)
      : style === 'weekday' ? weekdays[date.getDay()] : day
    return trayClockPreview(text, background, foreground)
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
