import './time-zone.css'

const commonZones = new Map([
  ['UTC', '协调世界时（UTC）'],
  ['Asia/Shanghai', '北京时间'],
  ['Asia/Hong_Kong', '香港'],
  ['Asia/Macau', '澳门'],
  ['Asia/Taipei', '台北'],
  ['Asia/Tokyo', '东京'],
  ['Asia/Seoul', '首尔'],
  ['Asia/Singapore', '新加坡'],
  ['Asia/Bangkok', '曼谷'],
  ['Asia/Kolkata', '新德里'],
  ['Asia/Dubai', '迪拜'],
  ['Europe/London', '伦敦'],
  ['Europe/Paris', '巴黎'],
  ['Europe/Berlin', '柏林'],
  ['America/New_York', '纽约'],
  ['America/Chicago', '芝加哥'],
  ['America/Denver', '丹佛'],
  ['America/Los_Angeles', '洛杉矶'],
  ['America/Toronto', '多伦多'],
  ['America/Vancouver', '温哥华'],
  ['Australia/Sydney', '悉尼'],
  ['Pacific/Auckland', '奥克兰'],
])
const otherZones = Intl.supportedValuesOf?.('timeZone').filter(zone => !commonZones.has(zone)) ?? []

export function TimeZoneSetting({ timeZone, onChange }: {
  timeZone: string
  onChange: (value: string) => void
}) {
  return (
    <label className="settings-toggle-row time-zone-setting">
      <strong>时区</strong>
      <select value={timeZone} onChange={event => onChange(event.currentTarget.value)}>
        <option value="">跟随系统</option>
        <optgroup label="常用时区">
          {Array.from(commonZones, ([zone, label]) => (
            <option key={zone} value={zone}>{label}</option>
          ))}
        </optgroup>
        {otherZones.length > 0 && (
          <optgroup label="更多时区">
            {otherZones.map(zone => <option key={zone}>{zone}</option>)}
          </optgroup>
        )}
      </select>
    </label>
  )
}
