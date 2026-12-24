import AppKit
import SwiftUI

struct Preferences: Codable, Equatable {
    var mondayFirst = false
    var showHolidays = true
    var showBadges = true
    var showLunar = true
    var background = "glass"
    var timeZone = ""
    var trayStyle = "original"
    var trayClock = false
    var trayClockFormat = ""
    var trayFormat = ""
    var removedAppleCalendarUrls = [String]()
    var autoCheckUpdates = true
    var apiKey = ""

    static func load(from defaults: UserDefaults) -> Preferences {
        if let data = defaults.data(forKey: "preferences"),
           let saved = try? JSONDecoder().decode(Preferences.self, from: data) {
            return saved
        }
        // 已发布的原生预览把四个开关和中文底色名分别写入 AppStorage。
        var preferences = Preferences()
        preferences.mondayFirst = defaults.bool(forKey: "mondayFirst")
        preferences.showHolidays = defaults.object(forKey: "showHolidays") as? Bool ?? true
        preferences.showBadges = defaults.object(forKey: "showBadges") as? Bool ?? true
        preferences.showLunar = defaults.object(forKey: "showLunar") as? Bool ?? true
        preferences.background = Palette.colors.first { $0.name == defaults.string(forKey: "background") }?.value ?? "glass"
        return preferences
    }

    func clock(_ core: CalendarCore) throws -> ClockSnapshot {
        try core.service("clock", ["timeZone": timeZone, "format": trayFormat,
                                   "clockFormat": trayClockFormat, "style": trayStyle])
    }

    var needsSeconds: Bool {
        trayFormat.contains("s") || (trayClock && (trayClockFormat.trimmingCharacters(in: .whitespaces).isEmpty
                                                    || trayClockFormat.contains("s")))
    }
}

struct YearMonth: Equatable {
    let year: Int
    let month: Int

    init(_ date: String) {
        year = Int(date.prefix(4))!
        month = Int(date.dropFirst(5).prefix(2))!
    }

    init(year: Int, month: Int) {
        self.year = year
        self.month = month
    }

    var key: String { String(format: "%04d-%02d", year, month) }

    func moving(_ delta: Int) -> YearMonth {
        let total = year * 12 + month - 1 + delta
        return YearMonth(year: total / 12, month: total % 12 + 1)
    }
}

enum CalendarMenu { case year, month, holiday, subscriptions }

@MainActor
final class CalendarModel: ObservableObject {
    let core: CalendarCore
    private let defaults: UserDefaults
    private var ics = ""
    private var almanacTask: Task<Void, Never>?
    private(set) var selected: String
    private(set) var visible = false
    var online = false
    var updateTray: (() -> Void)?

    @Published var preferences: Preferences {
        didSet {
            if preferences == oldValue { return }
            defaults.set(try? JSONEncoder().encode(preferences), forKey: "preferences")
            if oldValue.timeZone != preferences.timeZone || oldValue.trayStyle != preferences.trayStyle
                || oldValue.trayClockFormat != preferences.trayClockFormat || oldValue.trayFormat != preferences.trayFormat
                || oldValue.trayClock != preferences.trayClock || oldValue.background != preferences.background {
                refreshClock(force: true)
            }
            if preferences.showHolidays != oldValue.showHolidays || preferences.mondayFirst != oldValue.mondayFirst {
                resetHoliday()
                reloadMonth()
                if preferences.showHolidays && !oldValue.showHolidays { sync() }
            }
            if preferences.apiKey != oldValue.apiKey { loadAlmanac() }
            if preferences.autoCheckUpdates && !oldValue.autoCheckUpdates { checkUpdate(manual: false) }
        }
    }
    @Published private(set) var clock: ClockSnapshot
    @Published private(set) var state: CalendarState
    @Published private(set) var month: Month
    @Published private(set) var view: YearMonth
    @Published private(set) var holiday: String = "假期"
    @Published private(set) var status = ""
    @Published private(set) var almanac: AlmanacRecord?
    @Published private(set) var icsName = ""
    @Published private(set) var subscriptionBusy = false
    @Published private(set) var checkingUpdate = false
    @Published var menu: CalendarMenu?
    @Published var focusedDay: Int?

    init(core: CalendarCore = CalendarCore(), defaults: UserDefaults = .standard) throws {
        self.core = core
        self.defaults = defaults
        let preferences = Preferences.load(from: defaults)
        let now = try preferences.clock(core)
        self.preferences = preferences
        clock = now
        view = YearMonth(now.date)
        selected = now.date
        state = try core.service("state")
        month = try core.month(today: now.date, selected: now.date, viewMonth: "", preferences: preferences)
    }

    func show() {
        refreshClock()
        visible = true
        select(clock.date)
        sync()
    }

    func hide() {
        visible = false
        menu = nil
        focusedDay = nil
    }

    func refreshClock(force: Bool = false) {
        guard let now = try? preferences.clock(core), force || now != clock else { return }
        let oldDate = clock.date
        clock = now
        updateTray?()
        guard now.date != oldDate else { return }
        if selected == oldDate {
            selected = now.date
            if view == YearMonth(oldDate) { view = YearMonth(now.date) }
        }
        reloadMonth()
        loadAlmanac()
        sync()
        checkUpdate(manual: false)
    }

    func select(_ date: String) {
        guard ("1901-01-01"..."2099-12-31").contains(date) else { return }
        resetHoliday()
        selected = date
        view = YearMonth(date)
        reloadMonth()
        loadAlmanac()
    }

    func browse(_ next: YearMonth, keepHoliday: Bool = false) {
        guard (1901...2099).contains(next.year) else { return }
        view = next
        if !keepHoliday { resetHoliday() }
        reloadMonth()
        if keepHoliday, let option = month.holidays.first(where: { $0.label == holiday }) {
            chooseHoliday(option)
        }
    }

    func chooseHoliday(_ option: HolidayOption) {
        if !option.startDate.isEmpty { select(option.startDate) }
        holiday = option.label
        status = option.status
    }

    func resetHoliday() {
        menu = nil
        holiday = "假期"
        status = ""
    }

    func moveFocus(_ delta: Int) {
        let index = focusedDay ?? month.days.firstIndex(where: { $0.date == selected })
            ?? month.days.firstIndex(where: \.inMonth)!
        if month.days.indices.contains(index + delta) { focusedDay = index + delta }
    }

    func setLocalCalendar(contents: String, name: String) throws {
        let next = try core.month(today: clock.date, selected: selected, viewMonth: view.key,
                                  preferences: preferences, ics: contents, icsName: name)
        if !next.icsError.isEmpty { throw CalendarError(next.icsError) }
        ics = contents
        icsName = name
        month = next
    }

    func changeSubscription(_ action: String, _ fields: [String: Any]) async throws {
        subscriptionBusy = true
        defer {
            subscriptionBusy = false
            reloadState()
        }
        var values = fields
        values["today"] = clock.date
        let _: Bool = try await core.background(action, values)
    }

    func sync() {
        guard online else { return }
        let fields: [String: Any] = ["today": clock.date, "showHolidays": preferences.showHolidays]
        Task {
            let _: Bool? = try? await core.background("sync", fields)
            reloadState()
        }
    }

    func checkUpdate(manual: Bool) {
        guard !checkingUpdate, manual || (online && preferences.autoCheckUpdates) else { return }
        checkingUpdate = true
        Task {
            defer { checkingUpdate = false }
            do {
                let update: Update = try await core.background("checkUpdate", ["today": clock.date, "manual": manual])
                state.update = update
            } catch {
                status = error.localizedDescription
            }
        }
    }

    private func reloadState() {
        do {
            state = try core.service("state")
            reloadMonth(clearFocus: false)
        } catch {
            status = error.localizedDescription
        }
    }

    private func reloadMonth(clearFocus: Bool = true) {
        if clearFocus {
            menu = nil
            focusedDay = nil
        }
        do {
            month = try core.month(today: clock.date, selected: selected, viewMonth: view.key,
                                   preferences: preferences, ics: ics, icsName: icsName)
        } catch {
            status = error.localizedDescription
        }
    }

    private func loadAlmanac() {
        almanacTask?.cancel()
        almanac = nil
        guard visible, !preferences.apiKey.isEmpty else { return }
        let fields = ["date": selected, "today": clock.date, "apiKey": preferences.apiKey]
        if selected == clock.date {
            var cached: [String: Any] = fields
            cached["cachedOnly"] = true
            almanac = try? core.service("almanac", cached) as AlmanacRecord?
        }
        almanacTask = Task {
            let record: AlmanacRecord? = try? await core.background("almanac", fields)
            if !Task.isCancelled { almanac = record }
        }
    }
}
