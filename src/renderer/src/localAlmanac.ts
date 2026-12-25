import { Solar } from 'lunar-typescript'

export function getLocalAlmanac(year: number, month: number, day: number) {
  const lunar = Solar.fromYmd(year, month, day).getLunar()
  return {
    ganzhiYear: lunar.getYearInGanZhi() + '年',
    zodiac: lunar.getYearShengXiao(),
    good: lunar.getDayYi().join(' '),
    bad: lunar.getDayJi().join(' '),
  }
}
