import type { TrayStyle } from './preferences'

const weekdays = '日一二三四五六'

export function formatTrayDate(format: string, date: Date): string {
  const year = String(date.getFullYear())
  const month = String(date.getMonth() + 1)
  const day = String(date.getDate())
  const weekday = weekdays[date.getDay()]
  const values: Record<string, string> = {
    YYYY: year, YY: year.slice(-2),
    MM: month.padStart(2, '0'), M: month,
    DD: day.padStart(2, '0'), D: day,
    dddd: '星期' + weekday, ddd: '周' + weekday,
  }
  return (format.trim() || '日历 · YYYY-MM-DD').replace(
    /YYYY|YY|MM|M|DD|D|dddd|ddd/g, token => values[token],
  )
}

export function trayPreview(style: TrayStyle, date: Date): string {
  const day = String(date.getDate())
  if (style === 'original') {
    return new URL(`../../../src-tauri/icons/dates/${day}.png`, import.meta.url).href
  }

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
  return canvas.toDataURL()
}
