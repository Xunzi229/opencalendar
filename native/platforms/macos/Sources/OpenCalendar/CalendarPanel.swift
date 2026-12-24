import SwiftUI

struct CalendarPanel: View {
    @ObservedObject var model: CalendarModel
    let settings: (SettingsPage) -> Void
    let fitHeight: (CGFloat) -> Void
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @Namespace private var highlight
    @State private var hover: Int?
    @State private var gearHover = false
    @State private var compact = false

    var body: some View {
        ScrollView {
            VStack(spacing: 0) {
                toolbar
                if !model.status.isEmpty {
                    Text(model.status)
                        .font(.system(size: 12)).foregroundColor(.holidayRed)
                        .padding(.horizontal, 12).padding(.vertical, 6)
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .background(Color.restFill, in: RoundedRectangle(cornerRadius: 10))
                        .padding(.horizontal, 18).padding(.bottom, 8)
                }
                grid
                DayDetails(model: model)
                    .padding(.horizontal, 14)
                footer
            }
            .contentShape(Rectangle())
            .onTapGesture { model.menu = nil }
            .overlay { menus }
            .background {
                GeometryReader { bounds in
                    Color.clear
                        .onAppear {
                            compact = bounds.size.width <= 400
                            fitHeight(bounds.size.height)
                        }
                        .onChange(of: bounds.size.width) { compact = $0 <= 400 }
                        .onChange(of: bounds.size.height, perform: fitHeight)
                }
            }
        }
        .modifier(GlassBackground(palette: model.preferences.background))
    }

    private var toolbar: some View {
        HStack(spacing: 0) {
            Button { toggle(.year) } label: {
                Text(String(model.view.year) + "年")
                    .foregroundColor(model.menu == .year ? .holidayRed : .ink)
                    .frame(height: 34).padding(.leading, 2)
            }
            .accessibilityLabel("选择年份，\(String(model.view.year))年")
            Button { toggle(.month) } label: {
                HStack(spacing: 7) {
                    Text("\(model.view.month)月")
                        .foregroundColor(model.menu == .month ? .holidayRed : .ink)
                    Image(systemName: model.menu == .month ? "chevron.up" : "chevron.down")
                        .font(.system(size: 10, weight: .medium)).foregroundColor(.muted)
                }.frame(height: 34)
            }
            .accessibilityLabel("选择月份，\(model.view.month)月")
            Spacer(minLength: 6)
            HStack(spacing: 0) {
                arrow(-1)
                Button("今天") { model.select(model.clock.date) }
                    .font(.system(size: 13, weight: .semibold)).foregroundColor(.holidayRed)
                    .padding(.horizontal, 9).frame(height: 28)
                arrow(1)
            }
            .buttonStyle(HoverStyle())
            .padding(.horizontal, 3).frame(height: 34)
            .background(GlassCard(radius: 17))
            .calendarGlass(in: Capsule())
            Button { settings(.appearance) } label: {
                Image(systemName: "gearshape")
                    .font(.system(size: 17, weight: .medium))
                    .rotationEffect(.degrees(gearHover && !reduceMotion ? 30 : 0))
                    .foregroundColor(gearHover ? .focusBlue : .muted)
                    .animation(reduceMotion ? nil : .easeOut(duration: 0.26), value: gearHover)
                    .frame(width: 34, height: 34)
                    .background(GlassCard(radius: 17))
                    .calendarGlass(in: Circle())
                    .overlay(alignment: .topTrailing) {
                        if model.state.update.available { UpdateDot() }
                    }
            }
            .padding(.leading, 10)
            .onHover { gearHover = $0 }
            .accessibilityLabel(model.state.update.available ? "设置，有新版本" : "设置")
            .help(model.state.update.available ? "设置 · 发现新版本 \(model.state.update.latest)" : "设置")
        }
        .font(.system(size: compact ? 19 : 21, weight: .bold))
        .padding(.top, 19).padding(.bottom, 12).padding(.horizontal, compact ? 15 : 20)
    }

    private func arrow(_ delta: Int) -> some View {
        let next = model.view.moving(delta)
        let title = delta < 0 ? "上个月" : "下个月"
        return Button { model.browse(next) } label: {
            Image(systemName: delta < 0 ? "chevron.left" : "chevron.right")
                .font(.system(size: 12, weight: .medium))
                .frame(width: 29, height: 28).contentShape(Rectangle())
        }
        .disabled(!(1901...2099).contains(next.year))
        .accessibilityLabel(title).help(title)
    }

    private var grid: some View {
        let extra = model.month.hasEnabledSubscriptions
        return VStack(spacing: 0) {
            HStack(spacing: 0) {
                ForEach(model.month.weekdays, id: \.self) { label in
                    WeekdayLabel(name: label).frame(maxWidth: .infinity)
                }
            }
            .padding(.bottom, 7)
            Rectangle().fill(Color.softLine).frame(height: 1).padding(.bottom, 6)
            VStack(spacing: extra ? 8 : 3) {
                ForEach(0..<6, id: \.self) { row in
                    HStack(spacing: 0) {
                        ForEach(0..<7, id: \.self) { col in
                            dayCell(index: row * 7 + col)
                                .frame(maxWidth: .infinity)
                        }
                    }
                }
            }
            .animation(reduceMotion ? nil : .easeOut(duration: 0.18), value: hover)
            .accessibilityElement(children: .contain)
            .accessibilityLabel("月历，使用方向键移动，按回车选择日期")
        }
        .padding(.horizontal, compact ? 10 : 15).padding(.bottom, extra ? 18 : 13)
    }

    private func dayCell(index: Int) -> some View {
        let day = model.month.days[index]
        let today = day.date == model.clock.date
        let selected = day.date == model.selected
        let text = [day.date, model.preferences.showLunar ? day.label : "",
                    model.preferences.showBadges ? day.badge : "", day.eventDescription]
            .filter { !$0.isEmpty }.joined(separator: " ")
        return Button { model.select(day.date) } label: {
            DayLabel(day: day, today: today, selected: selected, preferences: model.preferences)
                .background {
                    if hover == index && !today && !selected {
                        GlassCard(radius: 22).matchedGeometryEffect(id: "hover", in: highlight)
                    }
                }
                .overlay {
                    if model.focusedDay == index {
                        Circle().strokeBorder(Color.focusBlue, lineWidth: 2).padding(-3)
                    }
                }
                .contentShape(Rectangle())
        }
        .disabled(!("1901-01-01"..."2099-12-31").contains(day.date))
        .onHover { inside in
            if inside { hover = index } else if hover == index { hover = nil }
        }
        .accessibilityLabel(text)
        .accessibilityAddTraits(selected ? .isSelected : [])
        .help(day.eventDescription)
    }

    private var footer: some View {
        HStack(spacing: 3) {
            if model.preferences.showHolidays {
                toolButton(.holiday, title: model.holiday, icon: "flag", caret: true)
            }
            toolButton(.subscriptions, title: "订阅", icon: "calendar.badge.plus", caret: model.month.hasSubscriptions)
            Spacer()
        }
        .padding(.horizontal, compact ? 10 : 16).padding(.top, 7).padding(.bottom, 10)
    }

    private func toolButton(_ menu: CalendarMenu, title: String, icon: String, caret: Bool) -> some View {
        Button {
            if menu == .subscriptions && !model.month.hasSubscriptions { settings(.subscriptions) }
            else { toggle(menu) }
        } label: {
            HStack(spacing: 7) {
                Image(systemName: icon).font(.system(size: 14))
                Text(title)
                if caret {
                    Image(systemName: model.menu == menu ? "chevron.down" : "chevron.up")
                        .font(.system(size: 9, weight: .medium))
                }
            }
            .padding(.horizontal, compact ? 6 : 9).frame(height: 31)
            .background { if model.menu == menu { GlassCard(radius: 16) } }
        }
        .font(.system(size: 12, weight: .medium)).foregroundColor(.muted)
        .buttonStyle(HoverStyle())
    }

    private func toggle(_ menu: CalendarMenu) {
        model.menu = model.menu == menu ? nil : menu
    }

    @ViewBuilder private var menus: some View {
        if let menu = model.menu {
            switch menu {
            case .year:
                ScrollViewReader { proxy in
                    ScrollView {
                        LazyVStack(spacing: 0) {
                            ForEach(1901...2099, id: \.self) { year in
                                choice(String(year) + "年", current: year == model.view.year) {
                                    model.browse(YearMonth(year: year, month: model.view.month), keepHoliday: true)
                                }.id(year)
                            }
                        }
                    }
                    .frame(height: 248)
                    .onAppear { proxy.scrollTo(model.view.year, anchor: .center) }
                }
                .menuCard(width: 114).padding(.top, 58).padding(.leading, compact ? 15 : 20)
                .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
            case .month:
                LazyVGrid(columns: Array(repeating: GridItem(.flexible(), spacing: 2), count: 3), spacing: 2) {
                    ForEach(1...12, id: \.self) { month in
                        choice("\(month)月", current: month == model.view.month) {
                            model.browse(YearMonth(year: model.view.year, month: month))
                        }
                    }
                }
                .menuCard(width: 184).padding(.top, 58).padding(.leading, compact ? 84 : 96)
                .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
            case .holiday:
                VStack(spacing: 0) {
                    choice("假期", current: model.holiday == "假期") { model.resetHoliday() }
                    ForEach(model.month.holidays, id: \.label) { item in
                        choice(item.label, current: model.holiday == item.label) { model.chooseHoliday(item) }
                            .disabled(item.startDate.isEmpty).opacity(item.startDate.isEmpty ? 0.46 : 1)
                    }
                }
                .menuCard(width: 114).padding(.leading, 16).padding(.bottom, 47)
                .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .bottomLeading)
            case .subscriptions:
                subscriptionMenu
                    .menuCard().padding(.horizontal, 16).padding(.bottom, 47)
                    .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .bottom)
            }
        }
    }

    private func choice(_ title: String, current: Bool, action: @escaping () -> Void) -> some View {
        Button(action: action) {
            Text(title)
                .fontWeight(current ? .semibold : .regular)
                .foregroundColor(current ? .holidayRed : .ink)
                .frame(maxWidth: .infinity, minHeight: 30)
                .background(current ? Color.restFill : .clear, in: Capsule())
                .contentShape(Rectangle())
        }
        .accessibilityAddTraits(current ? .isSelected : [])
        .buttonStyle(HoverStyle())
    }

    private var subscriptionMenu: some View {
        let month = model.month
        return VStack(spacing: 5) {
            HStack {
                Text("\(model.view.month) 月订阅 · \(month.monthEvents.count) 项").fontWeight(.semibold)
                Spacer()
                Button("管理订阅") { settings(.subscriptions) }.foregroundColor(.focusBlue)
            }
            .frame(height: 31).padding(.horizontal, 6)
            Divider()
            if month.subscriptionError {
                Text("部分日历更新失败，正显示缓存。可在管理订阅中重试。").foregroundColor(.muted)
            }
            if month.monthEvents.isEmpty {
                Text(month.hasEnabledSubscriptions ? "本月没有订阅节日" : "所有订阅均已隐藏")
                    .foregroundColor(.muted).padding(.vertical, 10)
            } else {
                ScrollView {
                    LazyVStack(spacing: 0) {
                        ForEach(Array(month.monthEvents.enumerated()), id: \.offset) { _, event in
                            Button { model.select(event.jumpDate) } label: {
                                HStack(spacing: 9) {
                                    Text("\(Int(event.jumpDate.suffix(2))!) 日").foregroundColor(.muted)
                                        .frame(width: 30, alignment: .trailing)
                                    Circle().fill(Color(hex: event.color)).frame(width: 8, height: 8)
                                    Text(event.title).lineLimit(1)
                                    Spacer()
                                    Text(event.name).font(.system(size: 11)).foregroundColor(.muted)
                                        .lineLimit(1).frame(maxWidth: 125, alignment: .trailing)
                                }
                                .padding(.horizontal, 7).frame(height: 35).contentShape(Rectangle())
                            }
                            .buttonStyle(HoverStyle()).help("\(event.range) · \(event.title) · \(event.name)")
                        }
                    }
                }
                .frame(height: min(175, CGFloat(month.monthEvents.count) * 35))
            }
        }
        .font(.system(size: 12))
    }
}

extension View {
    func menuCard(width: CGFloat? = nil) -> some View {
        padding(6).frame(width: width)
            .background(MenuSurface())
            .clipShape(RoundedRectangle(cornerRadius: 19))
            .overlay(RoundedRectangle(cornerRadius: 19).strokeBorder(.white.opacity(0.45)))
            .shadow(color: .black.opacity(0.15), radius: 10, y: 5)
    }
}
