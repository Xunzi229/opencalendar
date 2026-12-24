import SwiftUI

struct AppearanceSettings: View {
    @ObservedObject var model: CalendarModel
    @ObservedObject var navigation: SettingsNavigation
    let scroll: ScrollViewProxy
    @State private var trayExpanded = false
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            preview
            VStack(spacing: 6) {
                HStack {
                    Text("时区").font(.system(size: 14, weight: .semibold))
                    Spacer()
                    ZonePicker(model: model, navigation: navigation)
                        .frame(width: 268)
                }
                .zIndex(1)
                divider
                backgroundPicker
                divider
                SettingsToggle(title: "显示农历", hint: "在日期下方显示农历或内置节日名称",
                               isOn: $model.preferences.showLunar)
                divider
                SettingsToggle(title: "显示休班标记",
                               hint: model.preferences.showHolidays ? "以「休」「班」区分放假和调休补班" : "请先在「节日订阅」中启用法定节假日",
                               isOn: Binding(get: { model.preferences.showHolidays && model.preferences.showBadges },
                                             set: { model.preferences.showBadges = $0 }))
                    .disabled(!model.preferences.showHolidays)
            }
            .settingsCard(vertical: 9)
            .zIndex(1)
            TrayAppearance(model: model, expanded: $trayExpanded)
                .id("tray")
                .onChange(of: trayExpanded) { expanded in
                    if expanded {
                        withAnimation(reduceMotion ? nil : .easeOut(duration: 0.18)) {
                            scroll.scrollTo("tray", anchor: .top)
                        }
                    }
                }
            SettingsHint("更改会自动保存，并同步到月历和菜单栏。").padding(.horizontal, 3)
        }
        .onTapGesture { navigation.choosingZone = false }
    }

    private var divider: some View { Rectangle().fill(Color.softLine).frame(height: 1) }

    private var preview: some View {
        VStack(spacing: 5) {
            HStack(spacing: 4) {
                Text("月历预览").fontWeight(.semibold)
                Text("2026年2月").foregroundColor(.muted).font(.system(size: 12))
                Spacer(minLength: 0)
                HStack(spacing: 0) {
                    Text("每周起始日").foregroundColor(.muted).padding(.horizontal, 6)
                    ForEach([false, true], id: \.self) { monday in
                        let active = model.preferences.mondayFirst == monday
                        Button {
                            model.preferences.mondayFirst = monday
                        } label: {
                            Text(monday ? "周一" : "周日").fontWeight(active ? .semibold : .regular)
                                .foregroundColor(active ? .linkInk : .muted)
                                .frame(width: 40, height: 22)
                                .background { if active { GlassCard(radius: 11) } }
                        }
                        .buttonStyle(HoverStyle())
                        .accessibilityAddTraits(active ? .isSelected : [])
                    }
                }
                .font(.system(size: 12)).padding(2).background(Color.subtle, in: Capsule())
            }
            if let preview = try? model.core.month(today: "2026-02-11", selected: "2026-02-11", viewMonth: "",
                                                   preferences: model.preferences, preview: true),
               let index = preview.days.firstIndex(where: { $0.date == "2026-02-11" }) {
                HStack(spacing: 0) {
                    ForEach(0..<7, id: \.self) { column in
                        let day = preview.days[index / 7 * 7 + column]
                        VStack(spacing: 5) {
                            WeekdayLabel(name: day.weekday)
                            DayLabel(day: day, today: day.date == "2026-02-11", preferences: model.preferences)
                        }
                        .frame(maxWidth: .infinity)
                    }
                }
                .accessibilityHidden(true)
            }
        }
        .padding(.horizontal, 4)
    }

    private var backgroundPicker: some View {
        let value = model.preferences.background
        let custom = !Palette.colors.contains { $0.value == value }
        return HStack(spacing: 11) {
            Text("全局底色").font(.system(size: 14, weight: .semibold))
            Spacer(minLength: 0)
            ForEach(Palette.colors, id: \.value) { option in
                let chosen = value == option.value
                Button { model.preferences.background = option.value } label: {
                    Group {
                        if option.value == "glass" {
                            GlassWash()
                        } else {
                            Color(hex: option.value)
                        }
                    }.swatch(active: chosen)
                }
                .accessibilityLabel(option.name)
                .accessibilityAddTraits(chosen ? .isSelected : [])
                .help(option.value == "glass" ? "渐变玻璃（默认，跟随系统深浅色）" : option.name)
            }
            let color = Binding<Color>(get: { Color(hex: value) },
                                       set: { model.preferences.background = NSColor($0).hex })
            ColorPicker("自定义底色", selection: color, supportsOpacity: false)
                .labelsHidden().frame(width: 24, height: 24).opacity(0.02)
                .overlay {
                    AngularGradient(colors: [.pink, .yellow, .mint, .cyan, .purple, .pink], center: .center)
                        .swatch(active: custom).allowsHitTesting(false)
                }
                .help("自定义底色")
        }
    }
}

private extension View {
    func swatch(active: Bool) -> some View {
        frame(width: 24, height: 24)
            .clipShape(Circle())
            .overlay(Circle().strokeBorder(Color.softLine))
            .shadow(color: .black.opacity(0.15), radius: 1.5, y: 1)
            .overlay { if active { Circle().stroke(Color.linkInk, lineWidth: 2).padding(-3) } }
    }
}

private struct ZonePicker: View {
    @ObservedObject var model: CalendarModel
    @ObservedObject var navigation: SettingsNavigation
    private var open: Bool { navigation.choosingZone }
    @State private var options = [Zone]()
    @State private var label = ""
    @State private var query = ""
    @State private var active = 0
    @FocusState private var editing: Bool

    var body: some View {
        HStack(spacing: 6) {
            if open {
                TextField("搜索城市、时区或 UTC 时差", text: $query)
                    .accessibilityLabel("时区")
                    .focused($editing).textFieldStyle(.plain)
                    .onAppear { DispatchQueue.main.async { editing = true } }
                    .onSubmit { if options.indices.contains(active) { select(options[active]) } }
                    .onReceive(navigation.zoneMovement) { step in
                        active = max(0, min(options.count - 1, active + step))
                    }
                    .onChange(of: query) { term in
                        options = zones(term)
                        active = 0
                    }
            } else {
                Text(label).lineLimit(1)
                Spacer(minLength: 0)
                Text(model.clock.offset).font(.system(size: 12)).monospacedDigit().foregroundColor(.muted)
            }
            Image(systemName: open ? "chevron.up" : "chevron.down")
                .font(.system(size: 10, weight: .medium)).foregroundColor(.muted)
        }
        .padding(.horizontal, 11).frame(height: 32)
        .background(GlassCard(radius: 14))
        .contentShape(Rectangle())
        .onTapGesture {
            if !open {
                query = ""
                options = zones("")
                active = options.firstIndex { $0.zone == model.preferences.timeZone } ?? 0
            }
            navigation.choosingZone.toggle()
        }
        .onAppear {
            label = zones("").first { $0.zone == model.preferences.timeZone }?.label ?? "跟随系统"
        }
        .onChange(of: editing) { if !$0 { navigation.choosingZone = false } }
        .overlay(alignment: .topTrailing) {
            if open { choices.offset(y: 37) }
        }
    }

    private var choices: some View {
        ScrollViewReader { proxy in
            ScrollView {
                LazyVStack(spacing: 0) {
                    if options.isEmpty { SettingsHint("未找到匹配的时区").padding(10) }
                    ForEach(Array(options.enumerated()), id: \.element.zone) { index, item in
                        Button { select(item) } label: {
                            HStack {
                                Text(item.label).lineLimit(1)
                                Spacer()
                                Text(item.offset).foregroundColor(.muted).monospacedDigit()
                            }
                            .padding(.horizontal, 9).frame(height: 30)
                            .foregroundColor(item.zone == model.preferences.timeZone ? .linkInk : .ink)
                            .background(active == index ? Color.subtle : .clear, in: Capsule())
                            .contentShape(Rectangle())
                        }
                        .help(item.zone.isEmpty ? item.label : item.zone)
                        .accessibilityAddTraits(active == index ? .isSelected : [])
                        .onHover { if $0 { active = index } }
                    }
                }
            }
            .frame(height: min(154, max(40, CGFloat(options.count) * 30)))
            .onAppear {
                if options.indices.contains(active) { proxy.scrollTo(options[active].zone, anchor: .center) }
            }
            .onChange(of: active) { index in
                if options.indices.contains(index) { proxy.scrollTo(options[index].zone) }
            }
            .onChange(of: query) { _ in
                if let first = options.first { proxy.scrollTo(first.zone, anchor: .top) }
            }
        }
        .menuCard(width: 320)
    }

    private func zones(_ query: String) -> [Zone] {
        (try? model.core.service("zones", ["query": query])) ?? []
    }

    private func select(_ item: Zone) {
        model.preferences.timeZone = item.zone
        label = item.label
        navigation.choosingZone = false
    }
}

private struct TrayAppearance: View {
    @ObservedObject var model: CalendarModel
    @Binding var expanded: Bool
    private let styles = [("original", "原始样式"), ("day", "纯日号"), ("monthDay", "月/日"), ("weekday", "星期")]
    private let formats = [("HH:mm", "时分"), ("YYYY-MM-DD", "年月日"),
                           ("M月D日 ddd HH:mm", "含星期"), ("YYYY-MM-DD HH:mm:ss", "精确到秒")]

    var body: some View {
        let prefs = model.preferences
        let name = styles.first { $0.0 == prefs.trayStyle }?.1 ?? "原始样式"
        return VStack(alignment: .leading, spacing: 0) {
            Button { expanded.toggle() } label: {
                HStack(spacing: 9) {
                    if prefs.trayClock { Image(systemName: "clock").font(.system(size: 17)) }
                    else { sample(prefs.trayStyle, size: 20) }
                    Text("菜单栏显示").font(.system(size: 14, weight: .semibold)).foregroundColor(.ink)
                    Spacer()
                    Text(prefs.trayClock ? "自定义格式" : name)
                    Image(systemName: expanded ? "chevron.up" : "chevron.down").font(.system(size: 10))
                }
                .frame(height: 38).contentShape(Rectangle())
                .foregroundColor(.muted)
            }
            if expanded {
                HStack(spacing: 6) {
                    ForEach(styles, id: \.0) { style, label in
                        let current = !prefs.trayClock && prefs.trayStyle == style
                        Button {
                            model.preferences.trayStyle = style
                            model.preferences.trayClock = false
                        } label: {
                            VStack(spacing: 5) {
                                sample(style, size: 24)
                                Text(label)
                            }
                            .foregroundColor(current ? .linkInk : .ink)
                            .frame(maxWidth: .infinity).padding(.vertical, 7)
                            .background(GlassCard(radius: 14))
                            .overlay {
                                if current { RoundedRectangle(cornerRadius: 14).strokeBorder(Color.linkInk) }
                            }
                        }
                        .accessibilityAddTraits(current ? .isSelected : [])
                    }
                }.padding(.top, 3).padding(.bottom, 12)
                clockFields
            }
        }.font(.system(size: 12)).settingsCard(vertical: 0)
    }

    @ViewBuilder private var clockFields: some View {
        let prefs = model.preferences
        let active = prefs.trayClockFormat.isEmpty ? "YYYY-MM-DD HH:mm:ss" : prefs.trayClockFormat
        Divider()
        SettingsToggle(title: "自定义格式", hint: "菜单栏文字单行显示，自动适配系统外观。", isOn: $model.preferences.trayClock)
            .padding(.top, 9)
        HStack(spacing: 0) {
            ForEach(formats, id: \.0) { pattern, title in
                let chosen = prefs.trayClock && active == pattern
                Button {
                    model.preferences.trayClockFormat = pattern
                    model.preferences.trayClock = true
                } label: {
                    Text(title).foregroundColor(chosen ? .linkInk : .ink)
                        .frame(maxWidth: .infinity, minHeight: 23)
                        .background { if chosen { GlassCard(radius: 12) } }
                }.help(pattern)
            }
        }
        .padding(2).background(Color.subtle, in: Capsule()).padding(.top, 8)
        if prefs.trayClock {
            TextField("YYYY-MM-DD HH:mm:ss", text: limited(\.trayClockFormat, 48))
                .accessibilityLabel("自定义菜单栏格式").fieldStyle().padding(.vertical, 6)
            Text(model.clock.text).monospacedDigit().fontWeight(.medium)
            SettingsHint("试试 MM-DD 或 HH:mm:ss。时 HH / H　分 mm / m　秒 ss / s").padding(.top, 3)
        }
        Divider().padding(.vertical, 10)
        Text("悬停日期格式").font(.system(size: 13, weight: .semibold))
        TextField("日历 · YYYY-MM-DD", text: limited(\.trayFormat, 32))
            .accessibilityLabel("悬停日期格式").fieldStyle().padding(.vertical, 6)
        Text(model.clock.tooltip).monospacedDigit().foregroundColor(.linkInk)
        SettingsHint("年 YYYY / YY　月 MM / M　日 DD / D\n星期 ddd（\(model.clock.weekday)）或 dddd（星期\(model.clock.weekday.suffix(1))）。\n留空使用默认格式。")
            .padding(.top, 3)
        Button("恢复菜单栏默认设置") {
            var next = model.preferences
            next.trayStyle = "original"
            next.trayFormat = ""
            next.trayClock = false
            next.trayClockFormat = ""
            model.preferences = next
        }.foregroundColor(.linkInk).frame(maxWidth: .infinity, alignment: .trailing).padding(.vertical, 10)
    }

    private func limited(_ key: WritableKeyPath<Preferences, String>, _ limit: Int) -> Binding<String> {
        Binding(get: { model.preferences[keyPath: key] },
                set: { model.preferences[keyPath: key] = String($0.prefix(limit)) })
    }

    @ViewBuilder
    private func sample(_ style: String, size: CGFloat) -> some View {
        if style == "original" {
            TrayIcon(day: model.clock.day, palette: model.preferences.background, size: size)
        } else {
            let clock = model.clock
            let monthDay = "\(YearMonth(clock.date).month)/\(clock.day)"
            Text(style == "day" ? clock.day : (style == "monthDay" ? monthDay : clock.weekday))
                .font(.system(size: 13, weight: .medium)).frame(height: size)
        }
    }
}
