import SwiftUI

struct SubscriptionSettings: View {
    @ObservedObject var model: CalendarModel
    @State private var draft: Draft?
    @State private var confirming = false
    @State private var pendingURL: String?
    @State private var message = ""
    @State private var error = ""
    @FocusState private var enteringURL: Bool

    private struct Draft {
        var url = ""
        var name = ""
        var color: String
        var original: CalendarSubscription?
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 14) {
            SettingsToggle(title: "启用法定节假日", hint: "中国大陆放假调休和假期倒计时，独立于下方订阅。",
                           isOn: $model.preferences.showHolidays)
                .settingsCard(vertical: 12)
            Group {
                if let draft = Binding($draft) {
                    editor(draft)
                } else {
                    calendars
                }
            }
            .disabled(model.subscriptionBusy)
        }
    }

    private var calendars: some View {
        let items = model.state.subscriptions
        let subscribed = Set(items.map(\.url))
        let presets = model.state.presets.filter { !subscribed.contains($0.url) }
        let hidden = Set(model.preferences.removedAppleCalendarUrls)
        let available = presets.filter { !hidden.contains($0.url) }
        let removed = presets.filter { hidden.contains($0.url) }
        let colors = model.state.colors
        let failure = error.isEmpty ? model.state.subscriptionError : error
        return VStack(alignment: .leading, spacing: 10) {
            VStack(alignment: .leading, spacing: 4) {
                HStack {
                    Text(items.isEmpty ? "Apple 节假日日历" : "我的订阅")
                        .font(.system(size: 14, weight: .semibold))
                    Spacer()
                    SettingsButton("＋ 订阅链接") {
                        show(Draft(color: colors[items.count % colors.count].value))
                    }
                    .foregroundColor(.linkInk)
                }
                if !failure.isEmpty {
                    Text(failure).font(.system(size: 12)).foregroundColor(.holidayRed)
                } else if !message.isEmpty {
                    Text(message).font(.system(size: 12)).foregroundColor(.positive)
                } else {
                    SettingsHint("已显示的日历每天自动更新，不影响法定休班和假期倒计时。")
                }
            }
            if !items.isEmpty {
                rows(items, id: \.url) { subscriptionRow($0) }
                if !presets.isEmpty {
                    Text("Apple 节假日日历").fontWeight(.semibold).padding(.top, 5)
                }
            }
            if !available.isEmpty {
                rows(available, id: \.url) { preset in
                    marker(preset.color, size: 10)
                    Text(preset.name)
                    Spacer()
                    Button {
                        change("add", ["url": preset.url, "name": preset.name, "color": preset.color],
                               success: "已添加\(preset.name)", pending: preset.url)
                    } label: {
                        Text(pendingURL == preset.url ? "正在读取…" : "＋ 订阅")
                            .frame(minWidth: 60, minHeight: 26)
                            .padding(.horizontal, 10)
                            .background(Color.linkInk.opacity(0.1), in: Capsule())
                    }
                    .buttonStyle(HoverStyle()).font(.system(size: 12, weight: .medium))
                    .foregroundColor(.linkInk).accessibilityLabel("订阅\(preset.name)")
                    actionButton("移除", icon: "minus.circle") {
                        model.preferences.removedAppleCalendarUrls.append(preset.url)
                    }
                    .foregroundColor(.muted).help("从预设列表移除")
                    .accessibilityLabel("移除\(preset.name)预设")
                }
            }
            if !removed.isEmpty {
                DisclosureGroup("已移除的预设（\(removed.count)）") {
                    rows(removed, id: \.url) { preset in
                        Text(preset.name)
                        Spacer()
                        Button("恢复") {
                            model.preferences.removedAppleCalendarUrls.removeAll { $0 == preset.url }
                        }
                        .buttonStyle(HoverStyle())
                        .foregroundColor(.linkInk).accessibilityLabel("恢复\(preset.name)预设")
                    }
                    .padding(.top, 6)
                }
                .foregroundColor(.muted).font(.system(size: 12))
            }
            SettingsHint("订阅只读，无需登录 Apple 账户。覆盖年份由订阅源提供。")
            LocalCalendarRow(model: model)
        }
    }

    private func rows<Item, Content: View>(_ items: [Item], id: KeyPath<Item, String>,
                                           @ViewBuilder content: @escaping (Item) -> Content) -> some View {
        VStack(spacing: 0) {
            ForEach(items, id: id) { item in
                if item[keyPath: id] != items.first?[keyPath: id] {
                    Rectangle().fill(Color.softLine).frame(height: 1)
                }
                HStack(spacing: 10) { content(item) }
                    .padding(.vertical, 5).frame(minHeight: 41)
            }
        }
        .settingsCard(horizontal: 13, vertical: 0)
    }

    @ViewBuilder
    private func subscriptionRow(_ item: CalendarSubscription) -> some View {
        marker(item.color, size: 10).opacity(item.enabled ? 1 : 0.45)
        VStack(alignment: .leading, spacing: 2) {
            Text(item.name).font(.system(size: 13, weight: .medium)).help(item.name)
                .foregroundColor(item.enabled ? .ink : .muted)
            Text(pendingURL == item.url ? "更新中…" : item.enabled ? updatedAt(item) : "已隐藏，暂停自动更新")
                .monospacedDigit().foregroundColor(.muted)
            if !item.error.isEmpty {
                Text("更新失败，已保留缓存").foregroundColor(.holidayRed).help(item.error)
            }
        }
        .font(.system(size: 11)).lineLimit(1)
        .frame(maxWidth: .infinity, minHeight: 36, alignment: .leading)
        actionButton("刷新", icon: "arrow.clockwise") {
            change("refresh", ["url": item.url], success: "已更新订阅", pending: item.url)
        }
        .foregroundColor(.linkInk).help(pendingURL == item.url ? "更新中…" : "刷新")
        .accessibilityLabel("刷新\(item.name)")
        actionButton("编辑", icon: "pencil") {
            show(Draft(url: item.url, name: item.name, color: item.color, original: item))
        }
        .foregroundColor(.linkInk).help("编辑").accessibilityLabel("编辑\(item.name)")
        Toggle("显示\(item.name)", isOn: Binding(get: { item.enabled }, set: { enabled in
            change("edit", ["url": item.url, "name": item.name, "color": item.color, "enabled": enabled])
        }))
        .toggleStyle(CalendarSwitchStyle())
        .help(item.enabled ? "隐藏并暂停自动更新" : "显示并恢复自动更新")
    }

    private func actionButton(_ title: String, icon: String, action: @escaping () -> Void) -> some View {
        Button(action: action) {
            HStack(spacing: 4) {
                Image(systemName: icon).frame(width: 15)
                Text(title)
            }
            .font(.system(size: 12)).padding(.horizontal, 4)
            .frame(minHeight: 26).contentShape(Rectangle())
        }
        .buttonStyle(HoverStyle()).fixedSize()
    }

    private func updatedAt(_ item: CalendarSubscription) -> String {
        let date = Date(timeIntervalSince1970: Double(item.updatedAt) / 1000)
        let zone = TimeZone(identifier: model.preferences.timeZone) ?? .autoupdatingCurrent
        return date.formatted(.verbatim(
            "\(month: .defaultDigits)/\(day: .defaultDigits) \(hour: .twoDigits(clock: .twentyFourHour, hourCycle: .zeroBased)):\(minute: .twoDigits) 更新",
            timeZone: zone, calendar: Calendar(identifier: .gregorian)))
    }

    private func editor(_ draft: Binding<Draft>) -> some View {
        let value = draft.wrappedValue
        let editing = value.original != nil
        let valid = !(editing ? value.name : value.url).trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
        return VStack(alignment: .leading, spacing: 12) {
            Text(confirming ? "取消订阅" : editing ? "编辑订阅" : "通过链接订阅")
                .font(.system(size: 14, weight: .semibold))
            if confirming, let original = value.original {
                VStack(alignment: .leading, spacing: 5) {
                    Text(original.name).fontWeight(.semibold)
                    SettingsHint("移除订阅及本机缓存？这不会影响来源日历。")
                }
                .frame(maxWidth: .infinity, alignment: .leading)
                .settingsCard()
            } else {
                Grid(alignment: .leading, horizontalSpacing: 10, verticalSpacing: 12) {
                    GridRow {
                        Text(editing ? "来源域名" : "订阅地址").frame(width: 60, alignment: .leading)
                        if editing {
                            SettingsHint(URL(string: value.url)?.host ?? "")
                        } else {
                            TextField("https:// 或 webcal://", text: draft.url)
                                .accessibilityLabel("订阅地址")
                                .focused($enteringURL).onAppear { enteringURL = true }
                                .onChange(of: value.url) { _ in error = "" }
                                .fieldStyle()
                        }
                    }
                    GridRow {
                        Text("日历名称")
                        TextField(editing ? "请输入日历名称" : "可选，默认使用订阅源名称", text: draft.name)
                            .accessibilityLabel("日历名称").fieldStyle()
                    }
                    GridRow {
                        Text("标记颜色")
                        HStack(spacing: 11) {
                            ForEach(model.state.colors, id: \.value) { color in
                                let selected = value.color == color.value
                                Button { draft.color.wrappedValue = color.value } label: {
                                    marker(color.value, size: 20).overlay {
                                        if selected {
                                            Image(systemName: "checkmark").font(.system(size: 11, weight: .bold))
                                                .foregroundColor(.white)
                                            Circle().stroke(Color.linkInk, lineWidth: 2).padding(-3)
                                        }
                                    }
                                }
                                .help(color.name).accessibilityLabel(color.name)
                                .accessibilityAddTraits(selected ? .isSelected : [])
                            }
                        }
                        .padding(.vertical, 3)
                    }
                }
                .settingsCard()
                .onSubmit { if valid { save(value) } }
                if !editing {
                    SettingsHint("仅导入 ICS 中的全天事件。链接和节日保存在本机，请使用可信来源。")
                }
            }
            if !error.isEmpty {
                Text(error).font(.system(size: 12)).foregroundColor(.holidayRed)
            }
            HStack(spacing: 9) {
                if confirming {
                    Spacer()
                    SettingsButton("返回") { show(value) }
                    SettingsButton("确认移除") {
                        change("remove", ["url": value.url], success: "已取消订阅")
                    }.foregroundColor(.holidayRed)
                } else {
                    if editing {
                        Button("取消订阅") { show(value, confirming: true) }
                            .font(.system(size: 12)).foregroundColor(.holidayRed)
                    }
                    Spacer()
                    SettingsButton("取消") { show(nil) }
                    SettingsButton(editing ? "保存" : model.subscriptionBusy ? "正在读取…" : "订阅",
                                   primary: true) { save(value) }
                        .disabled(!valid)
                }
            }
        }
    }

    private func marker(_ color: String, size: CGFloat) -> some View {
        Circle().fill(Color(hex: color)).frame(width: size, height: size)
            .overlay(Circle().fill(RadialGradient(colors: [.white.opacity(0.65), .clear],
                                                  center: UnitPoint(x: 0.45, y: 0.15),
                                                  startRadius: 0, endRadius: size * 0.43)))
            .shadow(color: .black.opacity(0.13), radius: 1, y: 1)
    }

    private func show(_ draft: Draft?, confirming: Bool = false) {
        self.draft = draft
        self.confirming = confirming
        message = ""
        error = ""
    }

    private func save(_ value: Draft) {
        var fields: [String: Any] = ["url": value.url, "name": value.name, "color": value.color]
        if let original = value.original {
            fields["enabled"] = original.enabled
            change("edit", fields, success: "已保存更改")
        } else {
            change("add", fields, success: "已添加订阅")
        }
    }

    private func change(_ action: String, _ fields: [String: Any], success: String = "", pending: String? = nil) {
        pendingURL = pending
        message = ""
        error = ""
        Task {
            do {
                try await model.changeSubscription(action, fields)
                show(nil)
                message = success
            } catch {
                self.error = error.localizedDescription
            }
            pendingURL = nil
        }
    }
}
