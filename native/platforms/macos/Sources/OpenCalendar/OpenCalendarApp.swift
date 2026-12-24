import AppKit
import Network
import SwiftUI

@main
@MainActor
final class OpenCalendarApp: NSObject, NSApplicationDelegate, NSWindowDelegate {
    private var model: CalendarModel!
    private var item: NSStatusItem!
    private var popup: PopupWindow?
    private var settingsWindow: PopupWindow?
    private let settings = SettingsNavigation()
    private let network = NWPathMonitor()
    private var timer: Timer?
    private var appearance: NSKeyValueObservation?
    private var calendarSize = CGSize(width: 420, height: 514)
    private var lock: FileHandle?

    static func main() {
        let app = NSApplication.shared
        let delegate = OpenCalendarApp()
        app.setActivationPolicy(.accessory)
        app.delegate = delegate
        withExtendedLifetime(delegate) { app.run() }
    }

    func applicationDidFinishLaunching(_ notification: Notification) {
        do {
            let dir = CalendarCore.dataDirectory
            try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
            let fd = open(dir.appendingPathComponent("instance.lock").path, O_CREAT | O_WRONLY, 0o600)
            guard fd >= 0 else { throw CalendarError("无法打开日历数据目录") }
            lock = FileHandle(fileDescriptor: fd, closeOnDealloc: true)
            guard flock(fd, LOCK_EX | LOCK_NB) == 0 else { NSApp.terminate(nil); return }
            model = try CalendarModel()
        } catch {
            NSAlert(error: error).runModal()
            NSApp.terminate(nil)
            return
        }
        item = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
        item.button?.target = self
        item.button?.action = #selector(click)
        item.button?.sendAction(on: [.leftMouseUp, .rightMouseUp])
        model.updateTray = { [weak self] in self?.refreshTray() }
        appearance = NSApp.observe(\.effectiveAppearance, options: [.initial, .new]) { [weak self] _, _ in
            Task { @MainActor in self?.refreshTray() }
        }
        NSWorkspace.shared.notificationCenter.addObserver(self, selector: #selector(timeChanged),
                                                         name: NSWorkspace.didWakeNotification, object: nil)
        for name in [NSNotification.Name.NSSystemTimeZoneDidChange, .NSSystemClockDidChange] {
            NotificationCenter.default.addObserver(self, selector: #selector(timeChanged), name: name, object: nil)
        }
        network.pathUpdateHandler = { [weak self] path in
            Task { @MainActor in
                guard let model = self?.model else { return }
                let online = path.status == .satisfied
                if model.online == online { return }
                model.online = online
                if online {
                    model.sync()
                    model.checkUpdate(manual: false)
                }
            }
        }
        network.start(queue: .main)
    }

    @objc private func timeChanged() {
        timer?.invalidate()
        model.refreshClock(force: true)
    }

    private func refreshTray() {
        let clock = model.clock
        let prefs = model.preferences
        let title = prefs.trayClock ? clock.text : clock.preset
        if let button = item.button {
            button.toolTip = clock.tooltip
            button.title = title
            if title.isEmpty {
                let dark = NSApp.effectiveAppearance.bestMatch(from: [.darkAqua, .aqua]) == .darkAqua
                let icon = TrayIcon(day: clock.day, palette: prefs.background, size: 64)
                    .environment(\.colorScheme, dark ? .dark : .light)
                let image = ImageRenderer(content: icon).nsImage
                image?.size = NSSize(width: 19, height: 19)
                button.image = image
            } else {
                button.image = nil
                button.font = .monospacedDigitSystemFont(ofSize: 13, weight: .regular)
            }
        }
        let interval: TimeInterval = prefs.needsSeconds ? 1 : 60
        if timer?.isValid == true && timer?.timeInterval == interval { return }
        timer?.invalidate()
        let next = (floor(Date.now.timeIntervalSince1970 / interval) + 1) * interval
        let task = Timer(fireAt: Date(timeIntervalSince1970: next), interval: interval,
                         target: self, selector: #selector(tick), userInfo: nil, repeats: true)
        RunLoop.main.add(task, forMode: .common)
        timer = task
    }

    @objc private func tick() { model.refreshClock() }

    @objc private func click() {
        if NSApp.currentEvent?.type == .rightMouseUp || NSApp.currentEvent?.modifierFlags.contains(.control) == true {
            showTrayMenu()
        } else if model.visible {
            dismiss()
        } else {
            showCalendar()
        }
    }

    private func showCalendar() {
        dismiss()
        model.show()
        let window = PopupWindow(title: "OpenCalendar", size: calendarSize, resizable: true)
        window.keyAction = { [weak self] code in self?.calendarKey(code) == true }
        window.install(CalendarPanel(model: model, settings: showSettings) { [weak self, weak window] height in
            guard let self, let window, height > 0 else { return }
            self.calendarSize.height = ceil(height)
            self.position(window, size: self.calendarSize)
        })
        present(window, size: calendarSize)
    }

    private func calendarKey(_ code: UInt16) -> Bool {
        if model.menu != nil {
            if code == 53 { model.menu = nil; return true }
            return false
        }
        switch code {
        case 123: model.moveFocus(-1)
        case 124: model.moveFocus(1)
        case 125: model.moveFocus(7)
        case 126: model.moveFocus(-7)
        case 36, 49, 76:
            guard let index = model.focusedDay else { return false }
            model.select(model.month.days[index].date)
        default: return false
        }
        return true
    }

    private func showSettings(_ page: SettingsPage) {
        dismiss()
        model.refreshClock()
        let size = CGSize(width: 580, height: 460)
        if let settingsWindow {
            if page == .subscriptions { settings.page = page }
            present(settingsWindow, size: size)
            return
        }
        settings.page = page
        let window = PopupWindow(title: "日历设置", size: size)
        window.isMovableByWindowBackground = true
        window.keyAction = { [weak window, settings] code in
            let editor = window?.firstResponder as? NSTextView
            if editor?.hasMarkedText() == true { return false }
            return settings.key(code, editing: editor != nil)
        }
        window.install(SettingsPanel(model: model, navigation: settings, close: closeSettings))
        settingsWindow = window
        present(window, size: size)
    }

    private func closeSettings() {
        guard !model.subscriptionBusy else { return }
        dismiss()
        settingsWindow = nil
    }

    private func showTrayMenu() {
        dismiss()
        let size = CGSize(width: 228, height: 144)
        let window = PopupWindow(title: "日历菜单", size: size)
        let selection = TraySelection { [weak self] index in
            switch index {
            case 0: self?.showCalendar()
            case 1: self?.showSettings(.appearance)
            default: NSApp.terminate(nil)
            }
        }
        window.keyAction = { [weak self] code in
            if code == 48 { self?.dismiss(); return true }
            return selection.key(code)
        }
        window.install(TrayMenu(model: model, selection: selection))
        present(window, size: size)
    }

    private func present(_ window: PopupWindow, size: CGSize) {
        popup = window
        window.delegate = self
        window.dismissAction = { [weak self, weak window] in
            guard let self else { return }
            if window === self.settingsWindow { self.closeSettings() } else { self.dismiss() }
        }
        position(window, size: size)
        NSApp.activate(ignoringOtherApps: true)
        window.makeKeyAndOrderFront(nil)
        if !NSWorkspace.shared.accessibilityDisplayShouldReduceMotion {
            let reveal = CABasicAnimation(keyPath: "opacity")
            reveal.fromValue = 0
            reveal.toValue = 1
            reveal.duration = 0.20
            let slide = CABasicAnimation(keyPath: "transform.translation.y")
            slide.fromValue = -12
            slide.toValue = 0
            slide.duration = reveal.duration
            slide.timingFunction = CAMediaTimingFunction(controlPoints: 0.16, 1, 0.3, 1)
            window.contentView?.layer?.add(reveal, forKey: "reveal")
            window.contentView?.layer?.add(slide, forKey: "slide")
        }
    }

    private func position(_ window: PopupWindow, size: CGSize) {
        guard let button = item.button, let bar = button.window, let screen = bar.screen ?? NSScreen.main else { return }
        let anchor = bar.convertToScreen(button.convert(button.bounds, to: nil))
        let work = screen.visibleFrame.insetBy(dx: 6, dy: 6)
        let width = min(size.width, work.width)
        let height = min(size.height, work.height)
        let x = min(max(work.minX, anchor.midX - width / 2), work.maxX - width)
        let rect = NSRect(x: x.rounded(), y: work.maxY - height, width: width, height: height)
        if window.styleMask.contains(.resizable) {
            window.minSize = NSSize(width: min(380, work.width), height: height)
            window.maxSize = NSSize(width: min(630, work.width), height: height)
        }
        if rect != window.frame { window.setFrame(rect, display: true) }
    }

    func windowDidEndLiveResize(_ notification: Notification) {
        if let window = notification.object as? PopupWindow, model.visible {
            calendarSize.width = window.frame.width
            position(window, size: calendarSize)
        }
    }

    func applicationDidChangeScreenParameters(_ notification: Notification) {
        guard let popup else { return }
        position(popup, size: model.visible ? calendarSize : popup.frame.size)
    }

    func applicationDidResignActive(_ notification: Notification) {
        if popup?.attachedSheet == nil { dismiss() }
    }

    func windowDidResignKey(_ notification: Notification) {
        guard let window = notification.object as? PopupWindow, window === popup else { return }
        DispatchQueue.main.async { [weak self, weak window] in
            guard let self, let window, window === self.popup, !window.isKeyWindow,
                  window.attachedSheet == nil, !(NSApp.keyWindow is NSColorPanel) else { return }
            self.dismiss()
        }
    }

    private func dismiss() {
        guard let popup else { return }
        self.popup = nil
        if popup === settingsWindow { settings.choosingZone = false }
        popup.orderOut(nil)
        model.hide()
        if NSColorPanel.sharedColorPanelExists { NSColorPanel.shared.orderOut(nil) }
    }
}

private final class PopupWindow: NSPanel {
    override var canBecomeKey: Bool { true }
    var keyAction: ((UInt16) -> Bool)?
    var dismissAction: (() -> Void)?

    init(title: String, size: CGSize, resizable: Bool = false) {
        super.init(contentRect: NSRect(origin: .zero, size: size),
                   styleMask: resizable ? [.borderless, .resizable] : [.borderless],
                   backing: .buffered, defer: false)
        self.title = title
        isOpaque = false
        backgroundColor = .clear
        hasShadow = false
        isReleasedWhenClosed = false
        hidesOnDeactivate = false
        level = .popUpMenu
        collectionBehavior = [.moveToActiveSpace, .canJoinAllApplications, .fullScreenAuxiliary]
    }

    func install<Content: View>(_ root: Content) {
        let view = NSHostingView(rootView: root)
        view.sizingOptions = []
        view.wantsLayer = true
        contentView = view
    }

    override func sendEvent(_ event: NSEvent) {
        if event.type == .keyDown, event.modifierFlags.intersection([.command, .control, .option]).isEmpty {
            if keyAction?(event.keyCode) == true { return }
            if event.keyCode == 53 && !(firstResponder is NSTextView) { dismissAction?(); return }
        }
        super.sendEvent(event)
    }

    override func performKeyEquivalent(with event: NSEvent) -> Bool {
        if event.modifierFlags.intersection(.deviceIndependentFlagsMask) == .command {
            switch event.charactersIgnoringModifiers {
            case "v": return NSApp.sendAction(#selector(NSText.paste(_:)), to: nil, from: self)
            case "c": return NSApp.sendAction(#selector(NSText.copy(_:)), to: nil, from: self)
            case "x": return NSApp.sendAction(#selector(NSText.cut(_:)), to: nil, from: self)
            case "a": return NSApp.sendAction(#selector(NSText.selectAll(_:)), to: nil, from: self)
            case "w": dismissAction?(); return true
            case "q": NSApp.terminate(nil); return true
            default: break
            }
        }
        return super.performKeyEquivalent(with: event)
    }
}
