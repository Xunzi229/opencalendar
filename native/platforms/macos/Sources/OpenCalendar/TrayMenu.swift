import SwiftUI

struct TrayIcon: View {
    let day: String
    let palette: String
    let size: CGFloat
    @Environment(\.colorScheme) private var scheme

    var body: some View {
        let dark = palette == "glass" ? scheme == .dark : Palette.isDark(palette)
        let colors = dark ? ["#435a78", "#203659", "#342b58", "#19494f"]
                          : ["#ffffff", "#d2ebff", "#ded9ff", "#bdf4f1"]
        let shape = RoundedRectangle(cornerRadius: size / 8)
        ZStack(alignment: .top) {
            if palette == "glass" {
                LinearGradient(colors: colors.map(Color.init(hex:)), startPoint: .topLeading, endPoint: .bottomTrailing)
            } else {
                Color(hex: palette)
            }
            shape.strokeBorder(.white.opacity(dark ? 0.27 : 0.65), lineWidth: size / 32)
            Rectangle().fill(Color(hex: "#e5484d")).frame(height: size * 0.15625)
            Text(day).font(.system(size: size * 0.75, weight: .bold))
                .monospacedDigit().tracking(-size * 0.035).lineLimit(1).minimumScaleFactor(0.85)
                .foregroundColor(dark ? .white : Color(hex: "#15161a"))
                .padding(.top, size * 0.12)
        }
        .frame(width: size, height: size).clipShape(shape)
    }
}

final class TraySelection: ObservableObject {
    @Published var index: Int?
    let select: (Int) -> Void

    init(select: @escaping (Int) -> Void) { self.select = select }

    func key(_ code: UInt16) -> Bool {
        switch code {
        case 126: index = ((index ?? 0) + 2) % 3
        case 125: index = ((index ?? -1) + 1) % 3
        case 115: index = 0
        case 119: index = 2
        case 36, 49, 76: if let index { select(index) }
        default: return false
        }
        return true
    }
}

struct TrayMenu: View {
    @ObservedObject var model: CalendarModel
    @ObservedObject var selection: TraySelection
    @Namespace private var hover
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        VStack(spacing: 0) {
            item(0, "显示日历", "calendar")
            item(1, "设置…", "gearshape")
            Rectangle().fill(Color.softLine).frame(height: 1).padding(.horizontal, 12).frame(height: 8)
            item(2, "退出 OpenCalendar", "power")
        }
        .padding(8)
        .frame(width: 228, height: 144)
        .onHover { if !$0 { selection.index = nil } }
        .animation(reduceMotion ? nil : .easeOut(duration: 0.18), value: selection.index)
        .modifier(GlassBackground(palette: model.preferences.background))
    }

    private func item(_ index: Int, _ title: String, _ icon: String) -> some View {
        let active = selection.index == index
        let highlight: Color = index == 2 ? .holidayRed : .focusBlue
        return Button { selection.select(index) } label: {
            HStack(spacing: 12) {
                Image(systemName: icon).font(.system(size: 17))
                    .frame(width: 19)
                    .foregroundColor(active ? highlight : .muted)
                    .rotationEffect(.degrees(active && index == 1 && !reduceMotion ? 30 : 0))
                Text(title).font(.system(size: 14, weight: .medium))
                    .foregroundColor(active && index == 2 ? .holidayRed : .ink)
                Spacer()
            }
            .padding(.horizontal, 14).frame(height: 40)
            .background {
                if active { GlassCard(radius: 20).matchedGeometryEffect(id: "item", in: hover) }
            }
            .contentShape(Rectangle())
        }
        .onHover { if $0 { selection.index = index } }
    }
}
