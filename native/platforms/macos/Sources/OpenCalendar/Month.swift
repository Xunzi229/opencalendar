import CCalendar
import Foundation

struct CalendarCore {
    static let dataDirectory = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
        .appendingPathComponent("OpenCalendar.Native")
    let directory: URL

    init(directory: URL = dataDirectory) {
        self.directory = directory
    }

    func month(today: String, selected: String, viewMonth: String, preferences: Preferences,
               ics: String = "", icsName: String = "", preview: Bool = false) throws -> Month {
        let input: [String: Any] = [
            "today": today, "selected": selected, "viewMonth": viewMonth,
            "mondayFirst": preferences.mondayFirst, "showHolidays": preferences.showHolidays,
            "dataDir": preview ? "" : directory.path, "ics": ics, "icsName": icsName
        ]
        return try decode(input, using: oc_month)
    }

    func service<T: Decodable>(_ action: String, _ fields: [String: Any] = [:]) throws -> T {
        var input = fields
        input["action"] = action
        input["dataDir"] = directory.path
        let response: ServiceResponse<T> = try decode(input, using: oc_service)
        return response.data
    }

    func background<T: Decodable>(_ action: String, _ fields: [String: Any]) async throws -> T {
        try await Task.detached(priority: .utility) { try service(action, fields) as T }.value
    }

    private func decode<T: Decodable>(_ input: [String: Any],
                                      using call: (UnsafePointer<CChar>?) -> UnsafeMutablePointer<CChar>?) throws -> T {
        let json = String(decoding: try JSONSerialization.data(withJSONObject: input), as: UTF8.self)
        guard let result = json.withCString(call) else { throw CalendarError("无法读取日历数据") }
        defer { oc_free(result) }
        let bytes = Data(bytesNoCopy: result, count: strlen(result), deallocator: .none)
        return try JSONDecoder().decode(T.self, from: bytes)
    }
}

struct CalendarError: LocalizedError {
    let errorDescription: String?
    init(_ message: String) { errorDescription = message }
}

private struct ServiceResponse<T: Decodable>: Decodable {
    private enum Keys: CodingKey { case data, error }
    let data: T

    init(from decoder: Decoder) throws {
        let values = try decoder.container(keyedBy: Keys.self)
        if let error = try values.decodeIfPresent(String.self, forKey: .error) {
            throw CalendarError(error)
        }
        data = try values.decode(T.self, forKey: .data)
    }
}

struct Month: Decodable {
    let title: String
    let weekdays: [String]
    let days: [Day]
    let selected: Day
    let countdown: String
    let missingSchedule: Bool
    let holidays: [HolidayOption]
    let monthEvents: [MonthEvent]
    let hasSubscriptions, hasEnabledSubscriptions, subscriptionError: Bool
    let icsError: String
}

struct Day: Decodable {
    let date: String
    let day: Int
    let weekday, label, lunar, occasion, badge: String
    let inMonth: Bool
    let dots: [String]
    let groups: [EventGroup]

    let eventDescription: String
}

struct EventGroup: Decodable {
    let name, color, events: String
}

struct MonthEvent: Decodable {
    let name, color, title, range, jumpDate: String
}

struct HolidayOption: Decodable {
    let label, startDate, status: String
}

struct CalendarState: Decodable {
    let version, subscriptionError: String
    let presets: [Preset]
    let colors: [MarkerColor]
    let subscriptions: [CalendarSubscription]
    var update: Update
}

struct CalendarSubscription: Decodable {
    let url, name, color, error: String
    let updatedAt: Int64
    let enabled: Bool
}

struct Preset: Decodable {
    let url, name, color: String
}

struct MarkerColor: Decodable {
    let name, value: String
}

struct Update: Decodable {
    let date, latest, releaseUrl, downloadUrl: String
    let available, failed: Bool
}

struct AlmanacRecord: Decodable {
    let date, lunarMonthLabel, lunarDayLabel, ganzhiYear, zodiac, good, bad: String
}

struct ClockSnapshot: Decodable, Equatable {
    let date, weekday, offset, tooltip, text, preset: String
    var day: String { String(Int(date.suffix(2))!) }
}

struct Zone: Decodable {
    let zone, label, offset: String
}
