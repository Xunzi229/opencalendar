import AppKit
import SwiftUI
import UniformTypeIdentifiers

private let calendar = Calendar(identifier: .gregorian)
private let dateKey: DateFormatter = {
    let formatter = DateFormatter()
    formatter.locale = Locale(identifier: "en_US_POSIX")
    formatter.calendar = calendar
    formatter.timeZone = .autoupdatingCurrent
    formatter.dateFormat = "yyyy-MM-dd"
    return formatter
}()

@main
struct OpenCalendarApp: App {
    init() { NSApplication.shared.setActivationPolicy(.accessory) }

    var body: some Scene {
        MenuBarExtra {
            TimelineView(.everyMinute) { clock in
                CalendarPanel(today: dateKey.string(from: clock.date))
            }
        } label: {
            TimelineView(.everyMinute) { clock in
                Text("\(calendar.component(.day, from: clock.date))日")
            }
        }
        .menuBarExtraStyle(.window)
    }
}

private struct CalendarPanel: View {
    let today: String
    @AppStorage("mondayFirst") private var mondayFirst = false
    @AppStorage("showHolidays") private var showHolidays = true
    @AppStorage("showBadges") private var showBadges = true
    @AppStorage("showLunar") private var showLunar = true
    @AppStorage("background") private var background = Palette.glass
    @State private var selected: String?
    @State private var settings = false
    @State private var ics = ""
    @State private var fileName = ""
    @State private var importing = false
    @State private var importError = false

    private var selection: String { selected ?? today }

    var body: some View {
        VStack(spacing: 12) {
            if settings {
                preferences
            } else if let month = try? MonthRequest(today: today, selected: selection,
                                                   mondayFirst: mondayFirst, showHolidays: showHolidays,
                                                   ics: ics).load() {
                calendarBody(month)
            } else {
                Text("无法读取月历")
                Button("回到今天") { selected = nil }
                Button("设置") { settings = true }
            }
            HStack {
                Button { importing = true } label: {
                    Label(fileName.isEmpty ? "导入日历" : fileName, systemImage: "calendar.badge.plus")
                        .lineLimit(1)
                }
                .help("导入本地 ICS 文件中的非重复全天事件，本次运行有效")
                if !ics.isEmpty {
                    Button { ics = ""; fileName = "" } label: { Image(systemName: "xmark.circle") }
                        .help("移除已导入的日历")
                }
                Spacer()
                Button("退出 OpenCalendar") { NSApp.terminate(nil) }
            }
            .font(.caption)
            .foregroundStyle(.secondary)
            .buttonStyle(.plain)
        }
        .padding(16)
        .frame(width: 420)
        .modifier(GlassBackground(palette: background))
        .fileImporter(isPresented: $importing, allowedContentTypes: [UTType(filenameExtension: "ics") ?? .data]) { result in
            do {
                let url = try result.get()
                let scoped = url.startAccessingSecurityScopedResource()
                defer { if scoped { url.stopAccessingSecurityScopedResource() } }
                ics = try String(contentsOf: url, encoding: .utf8)
                fileName = url.lastPathComponent
            } catch {
                importError = true
            }
        }
        .alert("无法读取日历文件", isPresented: $importError) {
            Button("好", role: .cancel) {}
        }
    }

    private func move(_ months: Int) {
        guard let current = dateKey.date(from: selection),
              let next = calendar.date(byAdding: .month, value: months, to: current),
              (1901...2099).contains(calendar.component(.year, from: next)) else { return }
        selected = dateKey.string(from: next)
    }

    @ViewBuilder
    private func calendarBody(_ month: Month) -> some View {
        HStack {
            Text(month.title).font(.title2.bold())
            Spacer()
            HStack(spacing: 16) {
                Button { move(-1) } label: { Image(systemName: "chevron.left") }.help("上个月")
                Button("今天") { selected = nil }.foregroundStyle(.red)
                Button { move(1) } label: { Image(systemName: "chevron.right") }.help("下个月")
            }
            .padding(.horizontal, 14).frame(height: 32)
            .calendarGlass(in: Capsule())
            Button { settings = true } label: {
                Image(systemName: "gearshape").frame(width: 32, height: 32)
                    .calendarGlass(in: Circle())
            }.help("个性化设置")
        }
        .buttonStyle(.plain)

        let columns = Array(repeating: GridItem(.flexible(), spacing: 0), count: 7)
        LazyVGrid(columns: columns, spacing: 3) {
            ForEach(month.weekdays, id: \.self) { weekday in
                Text(weekday).font(.caption)
                    .foregroundColor(weekday == "周六" || weekday == "周日" ? .red : .secondary)
                    .padding(.bottom, 6)
            }
            ForEach(month.days, id: \.date) { day in
                DayCell(day: day, today: day.date == today, selected: day.date == selection,
                        showLunar: showLunar, showBadge: showBadges) {
                    if day.date >= "1901-01-01" && day.date <= "2099-12-31" { selected = day.date }
                }
            }
        }
        if let index = month.days.firstIndex(where: { $0.date == selection }) {
            let day = month.days[index]
            let events = day.events.joined(separator: "、")
            VStack(alignment: .leading, spacing: 8) {
                HStack {
                    Text("\(Int(day.date.dropFirst(5).prefix(2)) ?? 0)月\(day.day)日").font(.headline)
                    Text((today == selection ? "今天 · " : "") + month.weekdays[index % 7])
                    Text(day.occasion).foregroundStyle(.red).help(day.occasion)
                    Spacer(minLength: 0)
                    Label(day.lunar, systemImage: "moon").fixedSize()
                }
                if showHolidays {
                    Label(month.countdown, systemImage: "clock").foregroundStyle(.secondary)
                }
                if !ics.isEmpty {
                    Label(events.isEmpty ? "当天没有订阅事件" : events, systemImage: "calendar")
                        .help(events)
                }
            }
            .lineLimit(1).font(.callout).frame(maxWidth: .infinity, alignment: .leading)
            .padding(14)
            .calendarGlass(in: RoundedRectangle(cornerRadius: 20))
        }
    }

    private var preferences: some View {
        VStack(alignment: .leading, spacing: 18) {
            HStack {
                Text("个性化").font(.title2.bold())
                Spacer()
                Button("返回月历") { settings = false }
            }
            Picker("每周起始日", selection: $mondayFirst) {
                Text("周日").tag(false)
                Text("周一").tag(true)
            }.pickerStyle(.segmented)
            Picker("全局底色", selection: $background) {
                ForEach(Palette.allCases, id: \.self) { color in
                    Text(color.rawValue).tag(color)
                }
            }
            Divider()
            Toggle("显示农历", isOn: $showLunar)
            Toggle("法定节假日", isOn: $showHolidays)
            Toggle("显示休班标记", isOn: $showBadges).disabled(!showHolidays)
        }
        .toggleStyle(.switch)
        .padding(16)
        .calendarGlass(in: RoundedRectangle(cornerRadius: 20))
    }
}

private struct DayCell: View {
    let day: Day
    let today, selected, showLunar, showBadge: Bool
    let select: () -> Void
    @State private var hovered = false

    var body: some View {
        Button(action: select) {
            VStack(spacing: 1) {
                Text(String(day.day)).font(.system(size: 16, weight: .semibold))
                if showLunar {
                    Text(day.label).font(.system(size: 10)).lineLimit(1)
                }
            }
            .frame(width: 44, height: 44)
            .foregroundColor(today ? .white : (selected || day.badge == "休" ? .red : .primary))
            .background {
                if today {
                    Circle().fill(.red.gradient).shadow(color: .red.opacity(0.3), radius: 4, y: 2)
                } else if selected || hovered {
                    Circle().fill(.thinMaterial)
                    if selected { Circle().stroke(.red, lineWidth: 1.5) }
                }
            }
            .overlay(alignment: .topTrailing) {
                if showBadge && !day.badge.isEmpty {
                    Text(day.badge).font(.system(size: 9, weight: .medium))
                        .foregroundColor(day.badge == "休" ? .red : .blue)
                        .padding(2).background(.regularMaterial, in: Circle()).offset(x: 4, y: -1)
                }
            }
            .overlay(alignment: .bottom) {
                if !day.events.isEmpty { Circle().fill(.blue).frame(width: 5, height: 5) }
            }
            .opacity(day.inMonth ? 1 : 0.52)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .onHover { hovered = $0 }
        .accessibilityLabel(day.date + day.lunar + day.occasion)
    }
}
