using System.Net.NetworkInformation;
using System.Numerics;
using Microsoft.UI.Text;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Controls.Primitives;
using Microsoft.UI.Xaml.Documents;
using Microsoft.UI.Xaml.Input;
using Microsoft.UI.Xaml.Media;
using Windows.Foundation;
using Windows.System;
using Forms = System.Windows.Forms;
using static OpenCalendar.CalendarControls;

namespace OpenCalendar;

public sealed partial class MainWindow : Window
{
    private readonly PopupFrame frame;
    private readonly Tray tray;
    private readonly Button[] cells = new Button[42];
    private readonly DispatcherTimer timer = new() { Interval = TimeSpan.FromSeconds(30) };
    private SettingsWindow? settingsWindow;
    private Flyout? picker;
    private DateOnly selected, view;
    private CalendarMonth month = null!;
    private Almanac? almanac;
    private string ics = "";
    private string holiday = "";
    private string configError;
    private double width = 420;
    private (double Width, int X) resizeStart;
    internal Preferences Settings { get; private set; }
    internal ServiceState Data { get; private set; }
    internal Clock Clock { get; private set; }
    internal string IcsName { get; private set; } = "";
    internal bool Checking { get; private set; }
    internal string ConfigError => configError;

    public MainWindow()
    {
        InitializeComponent();
        Settings = Preferences.Load(out configError);
        Clock = CalendarCore.Now(Settings.TimeZone);
        Data = CalendarCore.State(Clock.Date);
        frame = new PopupFrame(this, Root);
        frame.Apply(Settings);
        frame.ThemeChanged += () =>
        {
            UpdateTray();
            if (frame.Visible) Draw();
        };
        frame.Hidden += () => picker?.Hide();
        CalendarPanel.SizeChanged += (_, e) => frame.ResizeHeight(e.NewSize.Height);
        BuildGrid();
        tray = new Tray(this);
        UpdateTray();
        timer.Tick += (_, _) => RefreshClock();
        timer.Start();
        var dispatcher = DispatcherQueue;
        NetworkChange.NetworkAvailabilityChanged += (_, e) =>
        {
            if (e.IsAvailable) dispatcher.TryEnqueue(Sync);
        };
        if (Settings.AutoCheckUpdates) CheckUpdate(false);
    }

    internal void ToggleCalendar()
    {
        if (frame.Visible) frame.Hide();
        // 点击托盘时系统先派发失焦，再派发鼠标抬起。
        else if (Environment.TickCount64 - frame.HiddenAt >= 250) Reveal();
    }

    internal void Reveal()
    {
        settingsWindow?.Hide();
        RefreshClock();
        Select(Clock.Date);
        if (configError.Length > 0) SetStatus(configError);
        Scroll.ChangeView(null, 0, null, true);
        CalendarPanel.Measure(new Size(width, double.PositiveInfinity));
        frame.Show(tray.Anchor, width, Math.Max(360, CalendarPanel.DesiredSize.Height));
        Sync();
    }

    internal void HideWindows()
    {
        frame.Hide();
        settingsWindow?.Hide();
    }

    internal void OpenSettings(bool subscriptions)
    {
        frame.Hide();
        RefreshClock();
        if (settingsWindow == null)
        {
            settingsWindow = new SettingsWindow(this);
            settingsWindow.Closed += (_, _) => settingsWindow = null;
        }
        settingsWindow.Show(tray.Anchor, subscriptions);
    }

    internal void Quit()
    {
        timer.Stop();
        tray.Dispose();
        Application.Current.Exit();
    }

    private void UpdateTray() => AppWindow.SetIcon(tray.Update(Clock, Settings.Background, frame.Dark));

    private void RefreshClock()
    {
        var previous = Clock;
        Clock = CalendarCore.Now(Settings.TimeZone);
        if (Clock == previous) return;
        settingsWindow?.RefreshDate();
        if (Clock.Date == previous.Date) return;
        if (selected == previous.Date)
        {
            selected = Clock.Date;
            if (view == First(previous.Date)) view = First(Clock.Date);
        }
        UpdateTray();
        if (frame.Visible)
        {
            Draw();
            LoadAlmanac();
        }
        Sync();
        if (Settings.AutoCheckUpdates) CheckUpdate(false);
    }

    internal void Save(Preferences next)
    {
        next.Save();
        configError = "";
        ApplyPreferences(next);
    }

    internal void RetryPreferences()
    {
        var next = Preferences.Load(out configError);
        if (configError.Length == 0) ApplyPreferences(next);
    }

    private void ApplyPreferences(Preferences next)
    {
        var previous = Settings;
        Settings = next;
        if (previous.Background != next.Background)
        {
            frame.Apply(next);
            UpdateTray();
        }
        if (previous.TimeZone != next.TimeZone) RefreshClock();
        if (previous.ApiKey != next.ApiKey) almanac = null;
        if (!previous.Holidays && next.Holidays) Sync();
        if (!previous.AutoCheckUpdates && next.AutoCheckUpdates) CheckUpdate(false);
    }

    internal void LoadLocal(string text, string name)
    {
        if (name.Length > 0)
        {
            if (string.IsNullOrWhiteSpace(text)) throw new InvalidOperationException("日历文件为空。");
            var check = CalendarCore.Month(Clock.Date, Clock.Date, Clock.Date, Settings, text, name);
            if (check.IcsError.Length > 0) throw new InvalidOperationException(check.IcsError);
        }
        ics = text;
        IcsName = name;
    }

    internal void ReloadSources()
    {
        Data = CalendarCore.State(Clock.Date);
        settingsWindow?.RefreshSources();
        if (frame.Visible) Draw();
    }

    private async void Sync()
    {
        try { await CalendarCore.Run<bool>(Clock.Date, "sync", new { showHolidays = Settings.Holidays }); }
        catch (InvalidOperationException) { /* 离线时使用原有日历，订阅行单独显示更新失败。 */ }
        ReloadSources();
    }

    internal async void CheckUpdate(bool manual)
    {
        if (Checking) return;
        Checking = true;
        settingsWindow?.RefreshUpdate();
        try
        {
            var update = await CalendarCore.Run<Update>(Clock.Date, "checkUpdate", new { manual });
            Data = Data with { Update = update };
        }
        catch (InvalidOperationException) { Data = Data with { Update = Data.Update with { Failed = true } }; }
        Checking = false;
        ShowUpdate();
        settingsWindow?.RefreshUpdate();
    }

    private void ShowUpdate()
    {
        var update = Data.Update;
        UpdateDot.Visibility = VisibleIf(update.Available);
        ToolTipService.SetToolTip(SettingsButton, update.Available ? $"设置 · 发现新版本 {update.Latest}" : "设置");
        AutomationProperties.SetName(SettingsButton, update.Available ? "设置，有新版本" : "设置");
    }

    private async void LoadAlmanac()
    {
        var apiKey = Settings.ApiKey;
        if (apiKey.Length == 0) return;
        var date = selected;
        if (date == Clock.Date && CalendarCore.CachedAlmanac(date, apiKey) is { } cached)
        {
            almanac = cached;
            DrawDetails();
        }
        Almanac? result;
        try { result = await CalendarCore.Run<Almanac?>(Clock.Date, "almanac", new { date, apiKey }); }
        catch (InvalidOperationException) { result = null; }
        if (selected != date || apiKey != Settings.ApiKey) return;
        almanac = result;
        DrawDetails();
    }

    private void BuildGrid()
    {
        Details.Shadow = new ThemeShadow();
        Details.Translation = new Vector3(0, 0, 5);
        if (frame.Animate)
        {
            Hover.TranslationTransition = new Vector3Transition { Duration = TimeSpan.FromMilliseconds(185) };
            Hover.OpacityTransition = new ScalarTransition { Duration = TimeSpan.FromMilliseconds(115) };
            Gear.RotationTransition = new ScalarTransition { Duration = TimeSpan.FromMilliseconds(260) };
            SettingsButton.PointerEntered += (_, _) =>
            {
                Gear.CenterPoint = new Vector3((float)Gear.ActualWidth / 2, (float)Gear.ActualHeight / 2, 0);
                Gear.Rotation = 30;
            };
            SettingsButton.PointerExited += (_, _) => Gear.Rotation = 0;
        }
        for (int column = 0; column < 7; column++)
        {
            WeekHeader.ColumnDefinitions.Add(new ColumnDefinition());
            Days.ColumnDefinitions.Add(new ColumnDefinition());
        }
        for (int row = 0; row < 6; row++) Days.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        for (int i = 0; i < cells.Length; i++)
        {
            int index = i;
            var button = ButtonFor("", () =>
            {
                bool keyboard = cells[index].FocusState == FocusState.Keyboard;
                Select(month.Days[index].Date);
                // 跨月重绘会复用原按钮，焦点应跟随选中的日期。
                if (keyboard) cells.First(cell => cell.IsTabStop).Focus(FocusState.Keyboard);
            }, "DayButton");
            button.PreviewKeyDown += (_, e) => NavigateDay(index, e);
            button.PointerEntered += (_, _) =>
            {
                var point = button.TransformToVisual(Days).TransformPoint(new Point());
                Hover.Translation = new Vector3((float)point.X, (float)point.Y, 0);
                var date = month.Days[index].Date;
                Hover.Opacity = date == selected || date == Clock.Date ? 0 : 1;
            };
            button.PointerExited += (_, _) => Hover.Opacity = 0;
            Grid.SetColumn(button, i % 7);
            Grid.SetRow(button, i / 7);
            cells[i] = button;
            Days.Children.Add(button);
        }
    }

    private void Draw()
    {
        month = CalendarCore.Month(Clock.Date, selected, view, Settings, ics, IcsName);
        YearButton.Content = $"{view.Year}年";
        MonthText.Text = $"{view.Month}月";
        Previous.IsEnabled = view > new DateOnly(1901, 1, 1);
        Next.IsEnabled = view < new DateOnly(2099, 12, 1);
        HolidayButton.Visibility = VisibleIf(Settings.Holidays);
        HolidayLabel.Text = holiday.Length > 0 ? holiday : "假期";
        SubscriptionArrow.Visibility = VisibleIf(month.HasSubscriptions);
        Days.RowSpacing = month.HasEnabledSubscriptions ? 2 : 3;
        Hover.Opacity = 0;
        ShowUpdate();
        WeekHeader.Children.Clear();
        for (int i = 0; i < 7; i++)
        {
            var header = Weekday(month.Weekdays[i], frame);
            Grid.SetColumn(header, i);
            WeekHeader.Children.Add(header);
        }
        var tabDate = month.Selected.InMonth ? selected : view;
        for (int i = 0; i < cells.Length; i++)
        {
            var day = month.Days[i];
            var button = cells[i];
            button.IsEnabled = day.Date.Year is >= 1901 and <= 2099;
            button.IsTabStop = day.Date == tabDate;
            var content = new StackPanel { Spacing = 1 };
            content.Children.Add(DayTile(day, day.Date == Clock.Date, day.Date == selected, Settings, frame));
            if (day.Dots.Length > 0)
            {
                var dots = new StackPanel
                {
                    Orientation = Orientation.Horizontal, HorizontalAlignment = HorizontalAlignment.Center,
                    Spacing = 2, Opacity = day.InMonth ? 1 : .55
                };
                foreach (var color in day.Dots) dots.Children.Add(Dot(color, 5));
                content.Children.Add(dots);
            }
            button.Height = month.HasEnabledSubscriptions ? 50 : 44;
            button.Content = content;
            ToolTipService.SetToolTip(button, day.EventDescription.Length > 0 ? day.EventDescription : null);
            AutomationProperties.SetName(button, $"{day.Date:yyyy-MM-dd} " +
                $"{(Settings.Lunar ? day.Label : "")} {(Settings.Badges ? day.Badge : "")} {day.EventDescription}" +
                (day.Date == Clock.Date ? " 今天" : "") + (day.Date == selected ? " 已选择" : ""));
        }
        DrawDetails();
    }

    private void DrawDetails()
    {
        var day = month.Selected;
        var record = almanac?.Date == selected ? almanac : null;
        DateText.Text = (selected.Year == view.Year ? "" : $"{selected.Year}年") + $"{selected.Month}月{selected.Day}日";
        WeekText.Text = (selected == Clock.Date ? "今天 · " : "") + day.Weekday;
        Occasion.Text = day.Occasion;
        ToolTipService.SetToolTip(Occasion, day.Occasion.Length > 0 ? day.Occasion : null);
        Lunar.Text = record is { LunarMonthLabel.Length: > 0, LunarDayLabel.Length: > 0 }
            ? record.LunarMonthLabel + record.LunarDayLabel : day.Lunar;
        Festival.Text = ((month.MissingSchedule ? "放假安排尚未收录  " : "") + $"{record?.GanzhiYear} {record?.Zodiac}").Trim();
        Festival.Visibility = VisibleIf(Festival.Text.Length > 0);
        AlmanacRows.Visibility = VisibleIf(record != null);
        Good.Text = record?.Good ?? "";
        Bad.Text = record?.Bad ?? "";
        Events.Visibility = VisibleIf(day.Groups.Length > 0);
        Events.Children.Clear();
        foreach (var group in day.Groups) Events.Children.Add(EventRow(group.Color, group.Events, group.Name));
        CountdownRow.Visibility = VisibleIf(Settings.Holidays);
        Countdown.Inlines.Clear();
        var parts = month.Countdown.Split(' ');
        for (int i = 0; i < parts.Length; i++)
        {
            var run = new Run { Text = (i == 0 ? "" : " ") + parts[i] };
            if (int.TryParse(parts[i], out _))
            {
                run.Foreground = frame["Red"];
                run.FontWeight = FontWeights.SemiBold;
                run.FontSize = 14;
            }
            Countdown.Inlines.Add(run);
        }
    }

    private Grid EventRow(string color, string title, string source, DateOnly? jump = null)
    {
        var row = new Grid { ColumnSpacing = 9 };
        int start = jump == null ? 0 : 1;
        if (jump != null) row.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(30) });
        row.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        row.ColumnDefinitions.Add(new ColumnDefinition());
        row.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        if (jump != null) row.Children.Add(Label($"{jump.Value.Day} 日", 11, frame["Muted"]));
        var dot = Dot(color, 8);
        var text = Label(title, 12, frame["Ink"]);
        text.TextWrapping = TextWrapping.Wrap;
        var name = Label(source, 11, frame["Muted"]);
        name.MaxWidth = 110;
        name.TextWrapping = TextWrapping.Wrap;
        name.TextAlignment = TextAlignment.Right;
        Grid.SetColumn(dot, start);
        Grid.SetColumn(text, start + 1);
        Grid.SetColumn(name, start + 2);
        row.Children.Add(dot);
        row.Children.Add(text);
        row.Children.Add(name);
        return row;
    }

    private void StartResize(object sender, DragStartedEventArgs e) => resizeStart = (width, Forms.Cursor.Position.X);

    private void ResizeCalendar(object sender, DragDeltaEventArgs e)
    {
        double delta = (Forms.Cursor.Position.X - resizeStart.X) / Root.XamlRoot.RasterizationScale;
        width = Math.Clamp(resizeStart.Width + (((Thumb)sender).HorizontalAlignment == HorizontalAlignment.Left ? -delta : delta), 380, 630);
        frame.ResizeWidth(width);
    }
}
