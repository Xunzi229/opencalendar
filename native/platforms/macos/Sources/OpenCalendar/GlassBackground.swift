import SwiftUI

enum Palette {
    static let colors: [(value: String, name: String)] = [
        ("#ffffff", "纯白"), ("#e0efff", "雾蓝"), ("#dcf5eb", "薄荷绿"),
        ("#fce6ed", "浅粉"), ("#202534", "深灰蓝"), ("glass", "渐变玻璃")
    ]

    static func isDark(_ hex: String) -> Bool {
        let rgb = NSColor(hex: hex)
        func linear(_ c: CGFloat) -> CGFloat {
            c <= 0.04045 ? c / 12.92 : pow((c + 0.055) / 1.055, 2.4)
        }
        return linear(rgb.redComponent) * 0.2126 + linear(rgb.greenComponent) * 0.7152
            + linear(rgb.blueComponent) * 0.0722 < 0.196
    }
}

extension NSColor {
    convenience init(hex: String) {
        let value = UInt32(hex.dropFirst(), radix: 16) ?? 0xffffff
        self.init(srgbRed: CGFloat(value >> 16) / 255, green: CGFloat(value >> 8 & 255) / 255,
                  blue: CGFloat(value & 255) / 255, alpha: 1)
    }

    var hex: String {
        let rgb = usingColorSpace(.sRGB) ?? .white
        return String(format: "#%02x%02x%02x", Int((rgb.redComponent * 255).rounded()),
                      Int((rgb.greenComponent * 255).rounded()), Int((rgb.blueComponent * 255).rounded()))
    }
}

extension Color {
    init(hex: String) { self.init(nsColor: NSColor(hex: hex)) }

    static func adaptive(_ light: String, _ dark: String) -> Color {
        Color(nsColor: NSColor(name: nil) { appearance in
            NSColor(hex: appearance.bestMatch(from: [.darkAqua, .aqua]) == .darkAqua ? dark : light)
        })
    }

    static let ink = adaptive("#1d2330", "#f3f5fa")
    static let muted = adaptive("#596477", "#b6c0d0")
    static let faded = adaptive("#6a778a", "#8793a5")
    static let holidayRed = adaptive("#bf263e", "#ff7d88")
    static let linkInk = adaptive("#5145ae", "#d0caff")
    static let switchTint = adaptive("#655acf", "#8476e6")
    static let positive = adaptive("#137851", "#62dca6")
    static let softLine = adaptive("#304e73", "#d2dfff").opacity(0.12)
    static let subtle = adaptive("#526889", "#d3e5ff").opacity(0.08)
    static let fieldFill = adaptive("#ffffff", "#0b101a").opacity(0.58)
    static let surface = adaptive("#f8fafd", "#282e39")
    static let restFill = adaptive("#fe485b", "#ff5c73").opacity(0.13)
    static let focusBlue = adaptive("#0067cc", "#70baff")
}

struct GlassWash: View {
    @Environment(\.colorScheme) private var scheme

    var body: some View {
        let dark = scheme == .dark
        ZStack {
            Color(hex: dark ? "#141a29" : "#f4f8ff").opacity(dark ? 0.87 : 0.77)
            EllipticalGradient(colors: [Color(hex: dark ? "#226bcc" : "#82caff").opacity(0.48), .clear],
                               center: UnitPoint(x: 0.95, y: -0.06), endRadiusFraction: 0.75)
            EllipticalGradient(colors: [Color(hex: dark ? "#7450dc" : "#a697ff").opacity(0.43), .clear],
                               center: .bottomLeading, endRadiusFraction: 0.82)
            EllipticalGradient(colors: [Color(hex: dark ? "#21afaf" : "#7be8e5").opacity(dark ? 0.26 : 0.42), .clear],
                               center: UnitPoint(x: 0.96, y: 1.08), endRadiusFraction: 0.7)
        }
    }
}

private struct WindowPalette: EnvironmentKey {
    static let defaultValue = "glass"
}

private extension EnvironmentValues {
    var windowPalette: String {
        get { self[WindowPalette.self] }
        set { self[WindowPalette.self] = newValue }
    }
}

struct MenuSurface: View {
    @Environment(\.windowPalette) private var palette

    var body: some View {
        if palette == "glass" {
            Color.surface.overlay(GlassWash().opacity(0.6))
        } else {
            Color(hex: palette)
        }
    }
}

struct GlassBackground: ViewModifier {
    let palette: String
    @Environment(\.colorScheme) private var systemScheme
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @Environment(\.accessibilityReduceTransparency) private var opaque
    @State private var pointer: CGPoint?

    private func light(in size: CGSize) -> UnitPoint {
        guard let pointer else { return UnitPoint(x: 0.22, y: 0) }
        return UnitPoint(x: pointer.x / size.width, y: pointer.y / size.height)
    }

    func body(content: Content) -> some View {
        let scheme: ColorScheme = palette == "glass" ? systemScheme : (Palette.isDark(palette) ? .dark : .light)
        let outline = RoundedRectangle(cornerRadius: 28)
        let dark = scheme == .dark
        content
            .font(.system(size: 13))
            .foregroundColor(.ink)
            .buttonStyle(.plain)
            .background {
                if palette == "glass" {
                    if opaque { Color.surface } else { WindowBlur() }
                    GlassWash()
                } else {
                    Color(hex: palette)
                }
                if !opaque {
                    GeometryReader { bounds in
                        RadialGradient(colors: [.white.opacity(dark ? 0.10 : 0.62), .clear],
                                       center: light(in: bounds.size), startRadius: 0, endRadius: 155)
                    }
                }
            }
            .overlay {
                outline.strokeBorder(Color.softLine, lineWidth: 1)
                outline.inset(by: 1).strokeBorder(
                    LinearGradient(colors: [.white.opacity(dark ? 0.26 : 0.90), .white.opacity(dark ? 0.07 : 0.43)],
                                   startPoint: .top, endPoint: .bottom), lineWidth: 1.2)
            }
            .clipShape(outline)
            .overlay {
                GeometryReader { bounds in
                    outline.strokeBorder(RadialGradient(colors: [.white.opacity(dark ? 0.32 : 1), .clear],
                                                         center: light(in: bounds.size),
                                                         startRadius: 0, endRadius: 120), lineWidth: 2)
                }
                .allowsHitTesting(false)
            }
            .onContinuousHover { phase in
                guard !reduceMotion && !opaque else { return }
                switch phase {
                case .active(let point): pointer = point
                case .ended: pointer = nil
                }
            }
            .environment(\.colorScheme, scheme)
            .environment(\.windowPalette, palette)
    }
}

private struct WindowBlur: NSViewRepresentable {
    func makeNSView(context: Context) -> NSVisualEffectView {
        let blur = NSVisualEffectView()
        blur.material = .popover
        blur.blendingMode = .behindWindow
        blur.state = .active
        return blur
    }

    func updateNSView(_ nsView: NSVisualEffectView, context: Context) {}
}

struct GlassCard: View {
    var radius: CGFloat = 21
    @Environment(\.colorScheme) private var scheme
    @Environment(\.accessibilityReduceTransparency) private var opaque

    var body: some View {
        let dark = scheme == .dark
        let shape = RoundedRectangle(cornerRadius: radius)
        let colors = dark ? [0.12, 0.03, 0.08] : [0.69, 0.32, 0.54]
        shape.fill(LinearGradient(colors: colors.map { .white.opacity($0) },
                                  startPoint: .topLeading, endPoint: .bottomTrailing))
            .background { if opaque { shape.fill(Color.surface) } }
            .overlay(shape.strokeBorder(
                LinearGradient(colors: [.white.opacity(dark ? 0.21 : 1), .white.opacity(dark ? 0.09 : 0.65)],
                               startPoint: .top, endPoint: .bottom), lineWidth: 1.5))
            .shadow(color: dark ? .black.opacity(0.28) : Color(hex: "#334479").opacity(0.14), radius: 4, y: 3)
    }
}

extension View {
    @ViewBuilder
    func calendarGlass<S: Shape>(in shape: S) -> some View {
        #if compiler(>=6.2)
        if #available(macOS 26, *) {
            glassEffect(.clear, in: shape)
        } else {
            background(.thinMaterial, in: shape)
        }
        #else
        background(.thinMaterial, in: shape)
        #endif
    }

    func settingsCard(horizontal: CGFloat = 16, vertical: CGFloat = 16) -> some View {
        frame(maxWidth: .infinity, alignment: .leading)
            .padding(.horizontal, horizontal)
            .padding(.vertical, vertical)
            .background(GlassCard(radius: 22))
    }

    func fieldStyle(height: CGFloat = 32) -> some View {
        textFieldStyle(.plain)
            .font(.system(size: 13))
            .padding(.horizontal, 11)
            .frame(height: height)
            .background(Color.fieldFill, in: RoundedRectangle(cornerRadius: 12))
            .overlay(RoundedRectangle(cornerRadius: 12).strokeBorder(Color.softLine))
    }
}
