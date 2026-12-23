import SwiftUI

extension View {
    @ViewBuilder
    func calendarGlass<S: Shape>(in shape: S) -> some View {
        #if compiler(>=6.2)
        if #available(macOS 26, *) {
            glassEffect(.regular, in: shape)
        } else {
            background(.thinMaterial, in: shape)
        }
        #else
        background(.thinMaterial, in: shape)
        #endif
    }
}

enum Palette: String, CaseIterable {
    case glass = "渐变玻璃", white = "纯白", blue = "雾蓝"
    case mint = "薄荷绿", pink = "浅粉", slate = "深灰蓝"

    var color: Color {
        switch self {
        case .glass: return .clear
        case .white: return .white
        case .blue: return Color(red: 0.88, green: 0.94, blue: 1)
        case .mint: return Color(red: 0.86, green: 0.96, blue: 0.92)
        case .pink: return Color(red: 0.99, green: 0.90, blue: 0.93)
        case .slate: return Color(red: 0.13, green: 0.15, blue: 0.20)
        }
    }
}

struct GlassBackground: ViewModifier {
    let palette: Palette
    @Environment(\.colorScheme) private var systemScheme
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @Environment(\.accessibilityReduceTransparency) private var opaque
    @State private var light = UnitPoint(x: 0.2, y: 0)

    func body(content: Content) -> some View {
        let scheme: ColorScheme = palette == .glass ? systemScheme : (palette == .slate ? .dark : .light)
        content.background {
            GeometryReader { bounds in
                ZStack {
                    if palette == .glass {
                        Color(nsColor: .windowBackgroundColor)
                        RadialGradient(colors: [.blue.opacity(0.23), .clear], center: .topTrailing,
                                       startRadius: 0, endRadius: 340)
                        RadialGradient(colors: [.purple.opacity(0.22), .clear], center: .bottomLeading,
                                       startRadius: 0, endRadius: 340)
                        RadialGradient(colors: [.mint.opacity(0.2), .clear], center: .bottomTrailing,
                                       startRadius: 0, endRadius: 240)
                    } else {
                        palette.color
                    }
                    if !opaque {
                        RadialGradient(colors: [.white.opacity(scheme == .dark ? 0.1 : 0.55), .clear],
                                       center: light, startRadius: 0, endRadius: 155)
                    }
                }
                .onContinuousHover { phase in
                    guard !reduceMotion && !opaque else { return }
                    switch phase {
                    case .active(let point):
                        light = UnitPoint(x: point.x / bounds.size.width, y: point.y / bounds.size.height)
                    case .ended:
                        light = UnitPoint(x: 0.2, y: 0)
                    }
                }
            }
        }
        .environment(\.colorScheme, scheme)
    }
}
