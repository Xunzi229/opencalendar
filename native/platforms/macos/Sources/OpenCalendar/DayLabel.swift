import SwiftUI

struct WeekdayLabel: View {
    let name: String
    var body: some View {
        Text(name).font(.system(size: 12, weight: .medium)).frame(height: 18)
            .foregroundColor(name == "周日" || name == "周六" ? .holidayRed : .muted)
    }
}

struct DayLabel: View {
    let day: Day
    let today: Bool
    var selected = false
    let preferences: Preferences

    private var ink: Color {
        if today { return .white }
        if selected { return .holidayRed }
        if !day.inMonth { return .faded }
        return day.badge == "休" ? .holidayRed : .ink
    }

    var body: some View {
        VStack(spacing: 0) {
            Text(String(day.day)).font(.system(size: 17, weight: .medium))
                .tracking(-0.35).monospacedDigit().foregroundColor(ink).frame(height: 20)
            if preferences.showLunar {
                Text(day.label).font(.system(size: 11)).lineLimit(1).frame(height: 15)
                    .foregroundColor(today || selected || !day.inMonth || day.badge == "休" ? ink : .muted)
            }
        }
        .frame(width: 44, height: 44)
        .background {
            if today {
                Circle()
                    .fill(RadialGradient(colors: [Color(hex: "#f43f51"), Color(hex: "#cd1539"), Color(hex: "#ed3753")],
                                         center: UnitPoint(x: 0.28, y: 0.14), startRadius: 0, endRadius: 43))
                    .overlay(Circle().fill(EllipticalGradient(colors: [.white.opacity(0.52), .clear],
                                                              center: .top, endRadiusFraction: 0.31)))
                    .overlay(Circle().strokeBorder(.white.opacity(0.43), lineWidth: 1))
                    .shadow(color: Color(hex: "#da244c").opacity(0.32), radius: 4, y: 3)
            } else if selected {
                Circle().fill(Color.restFill)
                GlassCard(radius: 22)
                Circle().strokeBorder(Color.holidayRed, lineWidth: 1.5)
            }
        }
        .overlay(alignment: .topTrailing) {
            if preferences.showBadges && !day.badge.isEmpty {
                let rest = day.badge == "休"
                Text(day.badge).font(.system(size: 10, weight: .medium))
                    .foregroundColor(rest ? .holidayRed : .muted)
                    .frame(width: 14, height: 14)
                    .background(today || selected ? Color.surface : (rest ? .restFill : .subtle),
                                in: RoundedRectangle(cornerRadius: 5))
                    .offset(x: 3)
            }
        }
        .overlay(alignment: .bottom) {
            HStack(spacing: 2) {
                ForEach(day.dots, id: \.self) { color in
                    Circle().fill(Color(hex: color)).frame(width: 5, height: 5)
                }
            }
            .opacity(day.inMonth ? 1 : 0.55).offset(y: 6)
        }
    }
}

struct DayDetails: View {
    @ObservedObject var model: CalendarModel

    var body: some View {
        let month = model.month
        let day = month.selected
        return VStack(alignment: .leading, spacing: 0) {
            summary(day)
            if month.missingSchedule || model.almanac != nil {
                HStack(spacing: 8) {
                    if month.missingSchedule { Text("放假安排尚未收录") }
                    if let record = model.almanac { Text("\(record.ganzhiYear) \(record.zodiac)") }
                }.foregroundColor(.muted).padding(.top, 4)
            }
            if !day.groups.isEmpty {
                Rectangle().fill(Color.softLine).frame(height: 1).padding(.top, 8).padding(.bottom, 4)
                ForEach(Array(day.groups.enumerated()), id: \.offset) { _, group in
                    HStack(spacing: 9) {
                        Circle().fill(Color(hex: group.color)).frame(width: 8, height: 8)
                        Text(group.events).fixedSize(horizontal: false, vertical: true)
                        Spacer(minLength: 0)
                        Text(group.name).font(.system(size: 11)).foregroundColor(.muted)
                            .multilineTextAlignment(.trailing).frame(maxWidth: 130, alignment: .trailing)
                    }
                    .padding(.vertical, 4)
                }
                Rectangle().fill(Color.softLine).frame(height: 1).padding(.top, 4)
            }
            if let record = model.almanac {
                VStack(alignment: .leading, spacing: 6) {
                    Divider()
                    almanacLine("宜", record.good, good: true)
                    almanacLine("忌", record.bad, good: false)
                    Divider()
                }.padding(.top, 8)
            }
            if !month.countdown.isEmpty {
                HStack(spacing: 6) {
                    Image(systemName: "clock").font(.system(size: 12)).foregroundColor(.holidayRed)
                    countdown(month.countdown)
                }
                .foregroundColor(.muted).frame(minHeight: 21).padding(.top, 6)
                .accessibilityElement(children: .combine)
                .accessibilityLabel("以今天为基准的假期倒计时，\(month.countdown)")
            }
        }
        .font(.system(size: 12))
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(.vertical, 13).padding(.horizontal, 16)
        .background(GlassCard())
    }

    private func summary(_ day: Day) -> some View {
        let date = YearMonth(day.date)
        let year = date.year == model.view.year ? "" : "\(date.year)年"
        let lunar = model.almanac.flatMap { record in
            record.lunarMonthLabel.isEmpty || record.lunarDayLabel.isEmpty
                ? nil : record.lunarMonthLabel + record.lunarDayLabel
        } ?? day.lunar
        return HStack(spacing: 8) {
            Text("\(year)\(date.month)月\(day.day)日")
                .font(.system(size: 16, weight: .bold)).tracking(-0.3).fixedSize()
            Text((day.date == model.clock.date ? "今天 · " : "") + day.weekday)
                .foregroundColor(.muted).fixedSize()
            if !day.occasion.isEmpty {
                Text(day.occasion).fontWeight(.semibold).foregroundColor(.holidayRed)
                    .lineLimit(1).help(day.occasion)
            }
            Spacer(minLength: 0)
            HStack(spacing: 5) {
                Image(systemName: "moon").font(.system(size: 12))
                Text(lunar)
            }
            .foregroundColor(.muted).fixedSize()
        }
        .frame(height: 24)
    }

    private func countdown(_ line: String) -> Text {
        guard let number = line.range(of: #"\d+(?= 天$)"#, options: .regularExpression) else {
            return Text(line)
        }
        return Text(line[..<number.lowerBound])
            + Text(line[number]).font(.system(size: 14, weight: .bold)).foregroundColor(.holidayRed)
            + Text(line[number.upperBound...])
    }

    private func almanacLine(_ label: String, _ value: String, good: Bool) -> some View {
        HStack(alignment: .firstTextBaseline, spacing: 8) {
            Text(label).fontWeight(.semibold).foregroundColor(good ? .holidayRed : .muted)
                .frame(width: 19, height: 19)
                .background(good ? Color.restFill : .subtle, in: RoundedRectangle(cornerRadius: 6))
            Text(value).fixedSize(horizontal: false, vertical: true)
        }
    }
}
