import CCalendar
import Foundation

struct MonthRequest: Encodable, Equatable {
    let today: String
    let selected: String
    let mondayFirst: Bool
    let showHolidays: Bool
    let ics: String

    func load() throws -> Month {
        let json = String(decoding: try JSONEncoder().encode(self), as: UTF8.self)
        guard let result = json.withCString({ oc_month($0) }) else {
            throw CocoaError(.fileReadCorruptFile)
        }
        defer { oc_free(result) }
        let bytes = Data(bytes: result, count: strlen(result))
        return try JSONDecoder().decode(Month.self, from: bytes)
    }
}

struct Month: Decodable {
    let title: String
    let weekdays: [String]
    let days: [Day]
    let countdown: String
}

struct Day: Decodable {
    let date: String
    let day: Int
    let label: String
    let lunar: String
    let occasion: String
    let badge: String
    let inMonth: Bool
    let events: [String]
}
