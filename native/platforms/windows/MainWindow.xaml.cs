using System.Runtime.InteropServices;
using System.Text.Json;
using Microsoft.UI;
using Microsoft.UI.Text;
using Microsoft.UI.Windowing;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Input;
using Microsoft.UI.Xaml.Media;
using Windows.Foundation;
using Windows.Graphics;
using Windows.Storage;
using Windows.Storage.Pickers;
using Windows.System;
using Windows.UI.ViewManagement;
using Color = Windows.UI.Color;
using Forms = System.Windows.Forms;

namespace OpenCalendar;

public sealed partial class MainWindow : Window
{
    private readonly record struct Preferences(int Palette, bool MondayFirst, bool Lunar, bool Badges, bool Holidays);
    private readonly string settingsPath = Path.Combine(
        Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "OpenCalendar.Native", "settings.json");
    private readonly UISettings system = new();
    private readonly Button[] cells = new Button[42];
    private Preferences settings = new(0, false, true, true, true);
    private DateOnly today = DateOnly.FromDateTime(DateTime.Now);
    private DateOnly selected;
    private string ics = "";
    private readonly DispatcherTimer timer = new() { Interval = TimeSpan.FromMinutes(1) };
    private readonly Forms.NotifyIcon tray = new();

    [DllImport("user32.dll")]
    private static extern uint GetDpiForWindow(IntPtr hwnd);

    public MainWindow()
    {
        InitializeComponent();
        AppWindow.SetIcon(Path.Combine(AppContext.BaseDirectory, "calendar.ico"));
        SystemBackdrop = new DesktopAcrylicBackdrop();
        var scale = GetDpiForWindow(WinRT.Interop.WindowNative.GetWindowHandle(this)) / 96d;
        AppWindow.ResizeClient(new SizeInt32 { Width = (int)(430 * scale), Height = (int)(546 * scale) });
        if (AppWindow.Presenter is OverlappedPresenter presenter)
            presenter.IsMaximizable = presenter.IsResizable = false;

        selected = today;
        BuildGrid();
        LoadPreferences();
        Root.ActualThemeChanged += (_, _) => Draw();
        Draw();
        var menu = new Forms.ContextMenuStrip();
        menu.Items.Add("显示日历", null, (_, _) => Reveal());
        menu.Items.Add("设置…", null, (_, _) =>
        {
            Reveal();
            SettingsButton.Flyout.ShowAt(SettingsButton);
        });
        menu.Items.Add(new Forms.ToolStripSeparator());
        menu.Items.Add("退出原生预览", null, (_, _) => Close());
        tray.ContextMenuStrip = menu;
        tray.MouseClick += (_, e) =>
        {
            if (e.Button != Forms.MouseButtons.Left) return;
            if (AppWindow.IsVisible && AppWindow.Presenter is OverlappedPresenter { State: not OverlappedPresenterState.Minimized })
                AppWindow.Hide();
            else Reveal();
        };
        UpdateTray();
        tray.Visible = true;
        timer.Tick += (_, _) =>
        {
            var now = DateOnly.FromDateTime(DateTime.Now);
            if (today == now) return;
            if (selected == today) selected = now;
            today = now;
            UpdateTray();
            Draw();
        };
        timer.Start();
        Closed += (_, _) =>
        {
            timer.Stop();
            tray.Visible = false;
            tray.Icon?.Dispose();
            tray.Dispose();
            menu.Dispose();
        };
    }

    private void Reveal()
    {
        if (AppWindow.Presenter is OverlappedPresenter { State: OverlappedPresenterState.Minimized } presenter)
            presenter.Restore();
        AppWindow.Show();
        Activate();
    }

    [DllImport("user32.dll")]
    private static extern bool DestroyIcon(IntPtr icon);

    private void UpdateTray()
    {
        using var bitmap = new System.Drawing.Bitmap(Path.Combine(AppContext.BaseDirectory, "dates", $"{today.Day}.png"));
        var handle = bitmap.GetHicon();
        var previous = tray.Icon;
        using var source = System.Drawing.Icon.FromHandle(handle);
        tray.Icon = (System.Drawing.Icon)source.Clone();
        DestroyIcon(handle);
        previous?.Dispose();
        tray.Text = $"OpenCalendar 原生预览 · {today:yyyy-MM-dd}";
    }

    private void LoadPreferences()
    {
        if (File.Exists(settingsPath))
        {
            try { settings = JsonSerializer.Deserialize<Preferences>(File.ReadAllText(settingsPath)); }
            catch (JsonException) { Events.Text = "设置文件无效，已恢复默认外观"; }
        }
        Palette.SelectedIndex = settings.Palette;
        MondayFirst.IsChecked = settings.MondayFirst;
        ShowLunar.IsChecked = settings.Lunar;
        ShowBadges.IsChecked = settings.Badges;
        ShowHolidays.IsChecked = settings.Holidays;
        ApplyTheme();
        Palette.SelectionChanged += (_, _) => SavePreferences();
        MondayFirst.Click += (_, _) => SavePreferences();
        ShowLunar.Click += (_, _) => SavePreferences();
        ShowBadges.Click += (_, _) => SavePreferences();
        ShowHolidays.Click += (_, _) => SavePreferences();
    }

    private void SavePreferences()
    {
        settings = new(Palette.SelectedIndex, MondayFirst.IsChecked == true,
            ShowLunar.IsChecked == true, ShowBadges.IsChecked == true, ShowHolidays.IsChecked == true);
        ApplyTheme();
        Draw();
        Directory.CreateDirectory(Path.GetDirectoryName(settingsPath)!);
        File.WriteAllText(settingsPath, JsonSerializer.Serialize(settings));
    }

    private void ApplyTheme() => Root.RequestedTheme = settings.Palette switch
    {
        0 => ElementTheme.Default, 5 => ElementTheme.Dark, _ => ElementTheme.Light
    };

    private void BuildGrid()
    {
        for (int column = 0; column < 7; column++)
        {
            WeekHeader.ColumnDefinitions.Add(new ColumnDefinition());
            Days.ColumnDefinitions.Add(new ColumnDefinition());
            var weekday = new TextBlock
            {
                FontSize = 13, HorizontalAlignment = HorizontalAlignment.Center,
                VerticalAlignment = VerticalAlignment.Center
            };
            Grid.SetColumn(weekday, column);
            WeekHeader.Children.Add(weekday);
        }
        for (int row = 0; row < 6; row++) Days.RowDefinitions.Add(new RowDefinition());
        for (int i = 0; i < cells.Length; i++)
        {
            var button = new Button
            {
                Height = 48, Width = 52, Padding = new Thickness(0), BorderThickness = new Thickness(0),
                Background = new SolidColorBrush(Colors.Transparent), CornerRadius = new CornerRadius(10),
                HorizontalAlignment = HorizontalAlignment.Center, VerticalAlignment = VerticalAlignment.Center
            };
            button.Click += (_, _) => Select(DateOnly.FromDayNumber((int)button.Tag));
            Grid.SetColumn(button, i % 7);
            Grid.SetRow(button, i / 7);
            cells[i] = button;
            Days.Children.Add(button);
        }
    }

    private void Draw()
    {
        var month = CalendarCore.Month(today, selected, settings.MondayFirst, settings.Holidays, ics);
        ShowBadges.IsEnabled = settings.Holidays;
        bool dark = Root.ActualTheme == ElementTheme.Dark;
        Root.Background = Surface(dark);
        Glint.Color = Color.FromArgb(dark ? (byte)32 : (byte)145, 255, 255, 255);
        var red = new SolidColorBrush(dark ? Rgb(0xff8895) : Rgb(0xc0223a));
        var ink = new SolidColorBrush(dark ? Rgb(0xf3f5fa) : Rgb(0x1d2330));
        Today.Foreground = Clock.Foreground = Occasion.Foreground = red;
        TitleText.Text = month.Title;
        Previous.IsEnabled = selected.Year > 1901 || selected.Month > 1;
        Next.IsEnabled = selected.Year < 2099 || selected.Month < 12;
        for (int i = 0; i < 7; i++)
        {
            var header = (TextBlock)WeekHeader.Children[i];
            header.Text = month.Weekdays[i];
            header.Foreground = header.Text is "周日" or "周六" ? red : ink;
            header.Opacity = .8;
        }
        for (int i = 0; i < cells.Length; i++)
        {
            var day = month.Days[i];
            var button = cells[i];
            button.Tag = day.Date.DayNumber;
            button.IsEnabled = day.Date.Year is >= 1901 and <= 2099;
            button.IsTabStop = day.Date == selected;
            button.Opacity = day.InMonth ? 1 : .55;
            button.Content = DayContent(day, ink, red);
            AutomationProperties.SetName(button, $"{day.Date:yyyy-MM-dd} {day.Label} {day.Badge} {day.Occasion}");
            if (day.Date != selected) continue;
            DateText.Text = $"{selected.Month}月{selected.Day}日";
            WeekText.Text = (today == selected ? "今天 · " : "") + month.Weekdays[i % 7];
            Occasion.Text = day.Occasion;
            ToolTipService.SetToolTip(Occasion, day.Occasion);
            Lunar.Text = day.Lunar;
            Events.Text = string.Join("、", day.Events);
            ToolTipService.SetToolTip(Events, Events.Text);
        }
        Countdown.Text = settings.Holidays ? month.Countdown : "已关闭法定节假日";
    }

    private Grid DayContent(CalendarDay day, Brush ink, Brush red)
    {
        var current = day.Date == today;
        var chosen = day.Date == selected;
        var text = current ? new SolidColorBrush(Colors.White) : chosen || day.Badge == "休" ? red : ink;
        var lines = new StackPanel { VerticalAlignment = VerticalAlignment.Center };
        lines.Children.Add(new TextBlock
        {
            Text = day.Day.ToString(), FontSize = 17, FontWeight = FontWeights.SemiBold,
            Foreground = text, TextAlignment = TextAlignment.Center
        });
        if (settings.Lunar)
            lines.Children.Add(new TextBlock
            {
                Text = day.Label, Foreground = text, FontSize = 11, Opacity = .85,
                TextAlignment = TextAlignment.Center, TextTrimming = TextTrimming.CharacterEllipsis
            });
        var tile = new Grid { Width = 52, Height = 48 };
        var circle = new Border { Child = lines, Width = 46, Height = 46, CornerRadius = new CornerRadius(23) };
        if (current) circle.Background = Gradient(Rgb(0xff5770), Rgb(0xcf1136));
        else if (chosen)
        {
            circle.Background = new SolidColorBrush(Color.FromArgb(32, 255, 255, 255));
            circle.BorderBrush = red;
            circle.BorderThickness = new Thickness(1.5);
        }
        tile.Children.Add(circle);
        if (settings.Badges && day.Badge.Length > 0)
            tile.Children.Add(new Border
            {
                CornerRadius = new CornerRadius(7), Width = 14, Height = 14, Margin = new Thickness(0, 2, 2, 0),
                HorizontalAlignment = HorizontalAlignment.Right, VerticalAlignment = VerticalAlignment.Top,
                Background = new SolidColorBrush(Root.ActualTheme == ElementTheme.Dark ? Rgb(0x31374c) : Rgb(0xfff1f3)),
                Child = new TextBlock
                {
                    Text = day.Badge, FontSize = 10, FontWeight = FontWeights.SemiBold,
                    Foreground = day.Badge == "休" ? red : ink, HorizontalAlignment = HorizontalAlignment.Center,
                    VerticalAlignment = VerticalAlignment.Center
                }
            });
        if (day.Events.Length > 0)
            tile.Children.Add(new Border
            {
                Width = 5, Height = 5, CornerRadius = new CornerRadius(3),
                Background = new SolidColorBrush(Rgb(0x648aff)), VerticalAlignment = VerticalAlignment.Bottom
            });
        return tile;
    }

    private Brush Surface(bool dark)
    {
        if (settings.Palette == 0)
            return dark
                ? Gradient(Rgb(0x182136, 236), Rgb(0x293353, 226), Rgb(0x284546, 232))
                : Gradient(Rgb(0xf5f8ff, 231), Rgb(0xc6e5ff, 211), Rgb(0xe4dfff, 221), Rgb(0xc8f6ef, 221));
        return new SolidColorBrush(Rgb(settings.Palette switch
        {
            2 => 0xe0efff, 3 => 0xdcf5eb, 4 => 0xfce6ed, 5 => 0x202534, _ => 0xffffff
        }));
    }

    private static Color Rgb(int hex, byte alpha = 255) =>
        Color.FromArgb(alpha, (byte)(hex >> 16), (byte)(hex >> 8), (byte)hex);

    private static LinearGradientBrush Gradient(params Color[] colors)
    {
        var brush = new LinearGradientBrush { EndPoint = new Point(1, 1) };
        for (int i = 0; i < colors.Length; i++)
            brush.GradientStops.Add(new GradientStop { Color = colors[i], Offset = (double)i / (colors.Length - 1) });
        return brush;
    }

    private void MoveLight(object sender, PointerRoutedEventArgs e)
    {
        if (!system.AnimationsEnabled) return;
        var point = e.GetCurrentPoint(Root).Position;
        Light.Center = Light.GradientOrigin = new Point(point.X / Root.ActualWidth, point.Y / Root.ActualHeight);
    }

    private void ResetLight(object sender, PointerRoutedEventArgs e) =>
        Light.Center = Light.GradientOrigin = new Point(.22, 0);

    private void Select(DateOnly date)
    {
        if (date.Year is < 1901 or > 2099) return;
        selected = date;
        Draw();
    }

    private void PreviousMonth(object sender, RoutedEventArgs e) => Select(selected.AddMonths(-1));
    private void NextMonth(object sender, RoutedEventArgs e) => Select(selected.AddMonths(1));
    private void GoToday(object sender, RoutedEventArgs e) => Select(today);

    private void NavigateDay(object sender, KeyRoutedEventArgs e)
    {
        int delta = e.Key switch
        {
            VirtualKey.Left => -1, VirtualKey.Right => 1, VirtualKey.Up => -7, VirtualKey.Down => 7, _ => 0
        };
        if (delta == 0) return;
        e.Handled = true;
        Select(selected.AddDays(delta));
        cells.First(cell => cell.IsTabStop).Focus(FocusState.Keyboard);
    }

    private async void OpenCalendarFile(object sender, RoutedEventArgs e)
    {
        Subscriptions.Hide();
        var picker = new FileOpenPicker();
        WinRT.Interop.InitializeWithWindow.Initialize(picker, WinRT.Interop.WindowNative.GetWindowHandle(this));
        picker.FileTypeFilter.Add(".ics");
        var file = await picker.PickSingleFileAsync();
        if (file == null) return;
        ics = await FileIO.ReadTextAsync(file);
        FileName.Text = file.Name;
        Clear.IsEnabled = true;
        Draw();
    }

    private void ClearFile(object sender, RoutedEventArgs e)
    {
        ics = "";
        FileName.Text = "尚未导入日历";
        Clear.IsEnabled = false;
        Draw();
    }
}
