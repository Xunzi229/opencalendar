import SwiftUI
import UniformTypeIdentifiers
import Combine

enum SettingsPage: String, CaseIterable {
    case appearance = "个性化", subscriptions = "节日订阅", almanac = "黄历服务", startup = "启动项", about = "关于"

    var icon: String {
        switch self {
        case .appearance: return "slider.horizontal.3"
        case .subscriptions: return "calendar.badge.plus"
        case .almanac: return "sun.max"
        case .startup: return "power"
        case .about: return "info.circle"
        }
    }
}

final class SettingsNavigation: ObservableObject {
    @Published var page: SettingsPage = .appearance {
        didSet { choosingZone = false }
    }
    @Published var choosingZone = false
    let zoneMovement = PassthroughSubject<Int, Never>()

    func key(_ code: UInt16, editing: Bool) -> Bool {
        if choosingZone {
            switch code {
            case 53: choosingZone = false
            case 125, 126: zoneMovement.send(code == 125 ? 1 : -1)
            default: return false
            }
            return true
        }
        guard !editing else { return false }
        let items = SettingsPage.allCases
        switch code {
        case 115: page = .appearance
        case 119: page = .about
        case 125, 126:
            let step = code == 125 ? 1 : -1
            page = items[(items.firstIndex(of: page)! + step + items.count) % items.count]
        default: return false
        }
        return true
    }
}

struct SettingsPanel: View {
    @ObservedObject var model: CalendarModel
    @ObservedObject var navigation: SettingsNavigation
    var close: () -> Void
    @Namespace private var highlight
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @FocusState private var focused: SettingsPage?
    private var page: SettingsPage { navigation.page }

    var body: some View {
        HStack(spacing: 0) {
            sidebar
            Rectangle().fill(Color.softLine).frame(width: 1)
            VStack(spacing: 0) {
                HStack {
                    Text(page.rawValue).font(.system(size: 20, weight: .bold))
                    Spacer()
                    Button(action: close) {
                        Image(systemName: "xmark").font(.system(size: 12, weight: .medium))
                            .foregroundColor(.muted).frame(width: 27, height: 27)
                            .background(GlassCard(radius: 14))
                    }
                    .accessibilityLabel("关闭设置").help("关闭设置")
                    .disabled(model.subscriptionBusy)
                }
                .padding(.horizontal, 22).padding(.top, 17).padding(.bottom, 13)
                ZStack {
                    ForEach(SettingsPage.allCases, id: \.self) { item in
                        ScrollViewReader { proxy in
                            ScrollView {
                                Group {
                                    switch item {
                                    case .appearance: AppearanceSettings(model: model, navigation: navigation, scroll: proxy)
                                    case .subscriptions: SubscriptionSettings(model: model)
                                    case .almanac: AlmanacSettings(model: model, active: page == item)
                                    case .startup: StartupSettings(model: model)
                                    case .about: AboutSettings(model: model)
                                    }
                                }
                                .frame(maxWidth: .infinity, alignment: .leading)
                                .padding(.horizontal, 22).padding(.top, 4).padding(.bottom, 12)
                            }
                        }
                        .opacity(page == item ? 1 : 0)
                        .disabled(page != item)
                        .accessibilityHidden(page != item)
                    }
                }
                Rectangle().fill(Color.softLine).frame(height: 1)
                HStack {
                    if page == .about {
                        Link("github.com/Xunzi229/opencalendar",
                             destination: URL(string: "https://github.com/Xunzi229/opencalendar")!)
                    } else {
                        Text("OpenCalendar · \(model.state.version)")
                    }
                    Spacer()
                    SettingsButton("完成", action: close).disabled(model.subscriptionBusy)
                        .foregroundColor(.ink)
                }
                .font(.system(size: 11)).foregroundColor(.muted)
                .padding(.horizontal, 22).padding(.top, 11).padding(.bottom, 13)
            }
        }
        .frame(width: 580, height: 460)
        .modifier(GlassBackground(palette: model.preferences.background))
    }

    private var sidebar: some View {
        VStack(alignment: .leading, spacing: 5) {
            HStack(spacing: 5) {
                DateIcon(clock: model.clock, size: 36)
                VStack(alignment: .leading, spacing: 2) {
                    Text("OpenCalendar").font(.system(size: 12, weight: .semibold)).tracking(-0.25)
                    Text("偏好设置").font(.system(size: 11)).foregroundColor(.muted)
                }
            }
            .padding(.bottom, 14)
            ForEach(SettingsPage.allCases, id: \.self) { item in
                let current = item == page
                Button { navigation.page = item } label: {
                    HStack(spacing: 10) {
                        Image(systemName: item.icon).font(.system(size: 16))
                            .frame(width: 19).foregroundColor(current ? .linkInk : .muted)
                        Text(item.rawValue).fontWeight(current ? .semibold : .medium)
                        Spacer(minLength: 0)
                        if item == .about && model.state.update.available { UpdateDot() }
                    }
                    .foregroundColor(current ? .linkInk : .ink)
                    .padding(.horizontal, 10).frame(height: 40).contentShape(Capsule())
                    .background {
                        if current {
                            GlassCard(radius: 20).matchedGeometryEffect(id: "selected", in: highlight)
                        }
                    }
                }
                .buttonStyle(HoverStyle())
                .focused($focused, equals: item)
                .accessibilityAddTraits(current ? .isSelected : [])
            }
            Spacer()
        }
        .animation(reduceMotion ? nil : .easeOut(duration: 0.19), value: page)
        .onChange(of: page) { focused = $0 }
        .padding(.vertical, 17).padding(.horizontal, 10)
        .frame(width: 149)
        .background(LinearGradient(colors: [.clear, Color.subtle, .clear], startPoint: .topLeading, endPoint: .bottom))
    }
}

struct DateIcon: View {
    let clock: ClockSnapshot
    let size: CGFloat

    var body: some View {
        VStack(spacing: -1) {
            Text(clock.weekday).font(.system(size: size * 0.28, weight: .semibold)).foregroundColor(.holidayRed)
            Text(clock.day).font(.system(size: size * 0.51, weight: .semibold)).monospacedDigit()
        }
        .frame(width: size, height: size)
        .background(MenuSurface())
        .clipShape(RoundedRectangle(cornerRadius: size / 4))
        .overlay(RoundedRectangle(cornerRadius: size / 4).strokeBorder(.white.opacity(0.47)))
        .shadow(color: .black.opacity(0.13), radius: 2, y: 1)
        .accessibilityElement(children: .ignore)
        .accessibilityLabel("今天 \(clock.date) \(clock.weekday)")
    }
}

struct SettingsHint: View {
    private let text: String
    init(_ text: String) { self.text = text }
    var body: some View {
        Text(text).font(.system(size: 12)).foregroundColor(.muted)
            .fixedSize(horizontal: false, vertical: true).lineSpacing(2)
    }
}

struct SettingsToggle: View {
    let title, hint: String
    @Binding var isOn: Bool

    var body: some View {
        HStack(spacing: 10) {
            VStack(alignment: .leading, spacing: 3) {
                Text(title).font(.system(size: 14, weight: .semibold))
                SettingsHint(hint)
            }
            Spacer(minLength: 0)
            Toggle(title, isOn: $isOn).toggleStyle(CalendarSwitchStyle())
                .accessibilityHint(hint)
        }
    }
}

struct CalendarSwitchStyle: ToggleStyle {
    @Environment(\.isEnabled) private var enabled
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    func makeBody(configuration: Configuration) -> some View {
        let active = configuration.isOn
        let fill = active ? Color.switchTint : Color.adaptive("#818a9a", "#a8b3c4").opacity(0.4)
        return Button { configuration.isOn.toggle() } label: {
            Capsule().fill(fill.gradient)
                .frame(width: 40, height: 24)
                .overlay(alignment: active ? .trailing : .leading) {
                    Circle().fill(.white).padding(2)
                        .shadow(color: .black.opacity(0.18), radius: 1.5, y: 1)
                }
                .opacity(enabled ? 1 : 0.48)
                .animation(reduceMotion ? nil : .easeOut(duration: 0.16), value: active)
        }
        .accessibilityRepresentation {
            Toggle(isOn: configuration.$isOn) { configuration.label }.toggleStyle(.switch)
        }
    }
}

struct SettingsButton: View {
    private let title: String
    private let primary: Bool
    private let action: () -> Void
    @Environment(\.isEnabled) private var enabled

    init(_ title: String, primary: Bool = false, action: @escaping () -> Void) {
        self.title = title
        self.primary = primary
        self.action = action
    }

    var body: some View {
        Button(action: action) {
            let label = Text(title).font(.system(size: 13, weight: .medium)).lineLimit(1)
                .padding(.horizontal, 14).frame(minWidth: 66, minHeight: 31)
            if primary {
                label.foregroundColor(.adaptive("#ffffff", "#202130"))
                    .background(Capsule().fill(Color.adaptive("#282936", "#ecedf7").gradient))
            } else {
                label.background(GlassCard(radius: 16))
            }
        }
        .fixedSize()
        .buttonStyle(HoverStyle())
        .opacity(enabled ? 1 : 0.5)
    }
}

struct LocalCalendarRow: View {
    @ObservedObject var model: CalendarModel
    @State private var importing = false
    @State private var error = ""

    var body: some View {
        VStack(alignment: .leading, spacing: 5) {
            HStack(spacing: 8) {
                Button { importing = true } label: {
                    Label("导入本地 ICS", systemImage: "square.and.arrow.down")
                }
                .foregroundColor(.linkInk)
                if !model.icsName.isEmpty {
                    Text(model.icsName).lineLimit(1).truncationMode(.middle)
                    Button {
                        try? model.setLocalCalendar(contents: "", name: "")
                        error = ""
                    } label: { Image(systemName: "xmark.circle") }
                    .help("移除本地日历").accessibilityLabel("移除本地日历")
                }
            }
            SettingsHint("本地日历仅在本次运行期间显示。")
            if !error.isEmpty { Text(error).foregroundColor(.holidayRed) }
        }
        .font(.system(size: 12))
        .fileImporter(isPresented: $importing, allowedContentTypes: [UTType(filenameExtension: "ics") ?? .data]) { result in
            do {
                let url = try result.get()
                let scoped = url.startAccessingSecurityScopedResource()
                defer { if scoped { url.stopAccessingSecurityScopedResource() } }
                let contents = try String(contentsOf: url, encoding: .utf8)
                guard !contents.isEmpty else { throw CalendarError("日历文件为空") }
                try model.setLocalCalendar(contents: contents, name: url.lastPathComponent)
                error = ""
            } catch {
                self.error = error.localizedDescription
            }
        }
    }
}

struct UpdateDot: View {
    var body: some View {
        Circle().fill(Color(hex: "#e52749").gradient)
            .frame(width: 8, height: 8)
            .overlay(Circle().stroke(Color.surface, lineWidth: 1.5))
            .accessibilityLabel("发现新版本")
    }
}

struct HoverStyle: ButtonStyle {
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @State private var hovering = false

    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .background(Capsule().fill(hovering ? Color.subtle : .clear))
            .scaleEffect(configuration.isPressed && !reduceMotion ? 0.95 : 1)
            .onHover { hovering = $0 }
    }
}
