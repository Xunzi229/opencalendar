import SwiftUI

struct AlmanacSettings: View {
    @ObservedObject var model: CalendarModel
    let active: Bool
    @State private var key = ""
    @State private var visible = false
    @State private var feedback = ""

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            HStack(spacing: 10) {
                Image(systemName: "sun.max").font(.system(size: 27))
                VStack(alignment: .leading, spacing: 3) {
                    Text("每日黄历").font(.system(size: 14, weight: .semibold))
                    SettingsHint("在日期详情中查看宜忌、干支和生肖。")
                }
            }
            .padding(.horizontal, 2)

            VStack(alignment: .leading, spacing: 9) {
                Text("TianAPI Key").font(.system(size: 14, weight: .semibold))
                HStack {
                    let input = Binding(get: { key }, set: { key = $0; feedback = "" })
                    Group {
                        if visible {
                            TextField("请输入 TianAPI Key", text: input)
                        } else {
                            SecureField("请输入 TianAPI Key", text: input)
                        }
                    }
                    .accessibilityLabel("TianAPI Key")
                    .onSubmit { save(key) }
                    Button { visible.toggle() } label: {
                        Image(systemName: visible ? "eye.slash" : "eye")
                            .foregroundColor(.muted).frame(width: 22, height: 26)
                    }
                    .help(visible ? "隐藏密钥" : "显示密钥")
                    .accessibilityLabel(visible ? "隐藏密钥" : "显示密钥")
                }
                .fieldStyle(height: 36)
                SettingsHint("未配置或 Key 失效时，黄历面板会自动隐藏。")
                HStack(spacing: 9) {
                    Spacer()
                    SettingsButton("清除") { save("") }
                    SettingsButton("保存", primary: true) { save(key) }
                }
                .padding(.top, 7)
                if !feedback.isEmpty {
                    Text(feedback).font(.system(size: 12)).foregroundColor(.positive)
                }
            }
            .settingsCard()
            SettingsHint("农历、法定假期和节日订阅无需密钥。").padding(.horizontal, 3)
        }
        .onAppear { key = model.preferences.apiKey }
        .onChange(of: active) { if !$0 { visible = false } }
        .onReceive(NotificationCenter.default.publisher(for: NSWindow.didResignKeyNotification)) { _ in
            visible = false
        }
    }

    private func save(_ value: String) {
        key = value.trimmingCharacters(in: .whitespacesAndNewlines)
        model.preferences.apiKey = key
        visible = false
        feedback = key.isEmpty ? "TianAPI Key 已清除" : "TianAPI Key 已保存"
    }
}

struct LoginItem {
    static let current = LoginItem(
        directory: FileManager.default.homeDirectoryForCurrentUser.appendingPathComponent("Library/LaunchAgents"),
        executable: Bundle.main.executablePath ?? CommandLine.arguments[0]
    )

    let directory: URL
    let executable: String
    private let label = "com.local.opencalendar.native"
    private var file: URL { directory.appendingPathComponent(label + ".plist") }

    func isEnabled() throws -> Bool {
        let data: Data
        do {
            data = try Data(contentsOf: file)
        } catch CocoaError.fileReadNoSuchFile {
            return false
        }
        guard let entry = try PropertyListSerialization.propertyList(from: data, format: nil) as? [String: Any] else {
            throw CocoaError(.propertyListReadCorrupt)
        }
        return entry["Disabled"] as? Bool != true && entry["RunAtLoad"] as? Bool == true
            && (entry["ProgramArguments"] as? [String])?.first == executable
    }

    func setEnabled(_ enabled: Bool) throws {
        if enabled {
            let entry: [String: Any] = [
                "Label": label, "ProgramArguments": [executable, "--autostart"], "RunAtLoad": true,
            ]
            let data = try PropertyListSerialization.data(fromPropertyList: entry, format: .xml, options: 0)
            try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
            try data.write(to: file, options: .atomic)
        } else {
            do {
                try FileManager.default.removeItem(at: file)
            } catch CocoaError.fileNoSuchFile { }
        }
    }
}

struct StartupSettings: View {
    @ObservedObject var model: CalendarModel
    @State private var enabled: Bool?
    @State private var error = ""

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            VStack(alignment: .leading, spacing: 14) {
                SettingsToggle(title: "开机自动启动", hint: "登录电脑后在后台运行 OpenCalendar。",
                               isOn: Binding(get: { enabled == true }, set: setEnabled))
                    .disabled(enabled == nil)
                Rectangle().fill(Color.softLine).frame(height: 1)
                HStack(spacing: 7) {
                    Circle().fill(enabled == true ? Color.positive : Color.faded).frame(width: 7, height: 7)
                    SettingsHint(enabled == nil ? "启动状态未知" : enabled == true ? "已开启，下次登录时自动启动" : "未开启")
                }
                if !error.isEmpty {
                    HStack {
                        Text(error).foregroundColor(.holidayRed)
                        Button("重新检测", action: refresh).foregroundColor(.linkInk)
                    }
                    .font(.system(size: 12))
                }
            }
            .settingsCard()

            Text("从托盘打开日历").font(.system(size: 14, weight: .semibold))
                .padding(.top, 10).padding(.leading, 3)
            VStack(spacing: 14) {
                usage("menubar.rectangle", "点击日期图标", "显示或隐藏月历")
                Rectangle().fill(Color.softLine).frame(height: 1)
                usage("line.3.horizontal", "右键点击图标", "打开托盘菜单")
            }
            .settingsCard()
        }
        .onAppear(perform: refresh)
        .onReceive(NotificationCenter.default.publisher(for: NSWindow.didBecomeKeyNotification)) { _ in refresh() }
    }

    private func usage(_ symbol: String, _ title: String, _ hint: String) -> some View {
        HStack(spacing: 10) {
            Image(systemName: symbol).font(.system(size: 16)).frame(width: 20)
            Text(title)
            Spacer()
            SettingsHint(hint)
        }
    }

    private func refresh() {
        enabled = try? LoginItem.current.isEnabled()
        error = enabled == nil ? "无法读取系统启动项，请重试" : ""
    }

    private func setEnabled(_ value: Bool) {
        do {
            try LoginItem.current.setEnabled(value)
            refresh()
            if enabled != value { error = "系统启动项未更新，请重试" }
        } catch {
            refresh()
            self.error = "更新开机自动启动失败，请重试"
        }
    }
}

struct AboutSettings: View {
    @ObservedObject var model: CalendarModel
    @State private var openFailed = false

    var body: some View {
        VStack(spacing: 10) {
            HStack(spacing: 10) {
                DateIcon(clock: model.clock, size: 52)
                VStack(alignment: .leading, spacing: 4) {
                    Text("OpenCalendar").font(.system(size: 22, weight: .bold)).tracking(-0.6)
                    SettingsHint("版本 \(model.state.version)")
                }
            }
            updatePanel
            Grid(horizontalSpacing: 12, verticalSpacing: 10) {
                GridRow {
                    feature("moon.stars", "农历月历", "公历与农历，一眼可见")
                    feature("calendar.badge.plus", "节日订阅", "按地区或日历链接添加")
                }
                GridRow {
                    feature("sun.max", "黄历宜忌", "按需连接黄历服务")
                    feature("menubar.rectangle", "托盘常驻", "需要时，随手打开")
                }
            }
            .settingsCard(vertical: 12)
        }
    }

    private var updatePanel: some View {
        let update = model.state.update
        let checking = model.checkingUpdate
        let status: String
        if checking { status = "正在检查更新…" }
        else if update.available { status = "发现新版本 \(update.latest)" }
        else if update.failed { status = "检查更新失败" }
        else { status = update.latest.isEmpty ? "软件更新" : "已是最新版本" }
        let hint: String
        if update.failed { hint = "请检查网络连接后重试" }
        else if update.available { hint = "下载完成后，请先退出当前应用" }
        else { hint = update.date.isEmpty ? "从 GitHub 获取最新正式版" : "上次检查 · \(update.date)" }
        return VStack(alignment: .leading, spacing: 10) {
            HStack {
                VStack(alignment: .leading, spacing: 4) {
                    Text(status).font(.system(size: 14, weight: .semibold))
                    SettingsHint(hint)
                }
                Spacer()
                if update.available {
                    SettingsButton("下载桌面正式版", primary: true) { open(update.downloadUrl) }
                        .disabled(checking)
                } else {
                    SettingsButton(checking ? "检查中…" : update.failed ? "重新检查" : "检查更新",
                                   primary: true, action: check)
                        .disabled(checking)
                }
            }
            if update.available {
                SettingsHint("此安装包为 Tauri 桌面正式版。")
            }
            Rectangle().fill(Color.softLine).frame(height: 1)
            HStack {
                Text("每天自动检查更新")
                Spacer()
                Toggle("每天自动检查更新", isOn: $model.preferences.autoCheckUpdates)
                    .toggleStyle(CalendarSwitchStyle())
            }
            if openFailed {
                Text("无法打开浏览器，请前往 GitHub 下载。").font(.system(size: 12)).foregroundColor(.holidayRed)
            }
            if !update.latest.isEmpty {
                HStack {
                    Button("查看发布说明 ↗") { open(update.releaseUrl) }
                    Spacer()
                    if update.available {
                        Button("重新检查", action: check).disabled(checking)
                    }
                }
                .font(.system(size: 12)).foregroundColor(.linkInk)
            }
        }
        .settingsCard(vertical: 12)
    }

    private func check() {
        openFailed = false
        model.checkUpdate(manual: true)
    }

    private func open(_ address: String) {
        openFailed = URL(string: address).map { !NSWorkspace.shared.open($0) } ?? true
    }

    private func feature(_ symbol: String, _ title: String, _ description: String) -> some View {
        HStack(spacing: 8) {
            Image(systemName: symbol).font(.system(size: 17)).frame(width: 20)
            VStack(alignment: .leading, spacing: 3) {
                Text(title).fontWeight(.semibold)
                Text(description).font(.system(size: 11)).foregroundColor(.muted)
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}
