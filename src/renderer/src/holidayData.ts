import holidayFeed from '../../../holidays.json'
import { parseHolidayFeed } from './holidaySync'

export { holidaySync, HOLIDAY_RETRY_MINUTES } from './holidaySync'
export const holidayRangesByYear = parseHolidayFeed(holidayFeed)
