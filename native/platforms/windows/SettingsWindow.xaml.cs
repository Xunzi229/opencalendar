using System.Runtime.InteropServices;
using Microsoft.UI;
using Microsoft.UI.Text;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Input;
using Microsoft.UI.Xaml.Media;
using Windows.Foundation;
using Windows.System;
using IconPath = Microsoft.UI.Xaml.Shapes.Path;
using static OpenCalendar.CalendarControls;

namespace OpenCalendar;

public sealed partial class SettingsWindow : Window
{
    private static readonly (string Name, string Icon)[] Pages =
    [
        ("个性化", "AppearanceIcon"), ("节日订阅", "SubscriptionIcon"), ("黄历服务", "AlmanacIcon"),
        ("启动项", "PowerIcon"), ("关于", "InfoIcon")
    ];

    private readonly MainWindow owner;
    private readonly PopupFrame frame;
    private readonly Button[] buttons = new Button[Pages.Length];
    private readonly IconPath[] icons = new IconPath[Pages.Length];
    private readonly TextBlock[] labels = new TextBlock[Pages.Length];
    private readonly StackPanel[] panels;
    private readonly Border updateDot = Dot("#e5484d", 8);
    private Preferences Settings => owner.Settings;
    private int page;
    private bool binding;
    private Zone[] zones = [];

    internal SettingsWindow(MainWindow owner)
    {
        this.owner = owner;
        InitializeComponent();
        frame = new PopupFrame(this, Root);
        if (frame.Animate)
            ActivePage.TranslationTransition = new Vector3Transition { Duration = TimeSpan.FromMilliseconds(240) };
        panels = [Appearance, Subscriptions, AlmanacPage, StartupPage, About];
        for (int i = 0; i < buttons.Length; i++)
        {
            int index = i;
            var (name, icon) = Pages[i];
            var button = ButtonFor(name, () => SelectPage(index));
            button.Height = 40;
            button.HorizontalAlignment = HorizontalAlignment.Stretch;
            button.HorizontalContentAlignment = HorizontalAlignment.Stretch;
            button.CornerRadius = new CornerRadius(22);
            var line = new Grid();
            icons[i] = new IconPath { Style = Resource(icon), HorizontalAlignment = HorizontalAlignment.Left };
            line.Children.Add(icons[i]);
            labels[i] = new TextBlock { Text = name, FontSize = 13, Margin = new Thickness(29, 0, 0, 0) };
            line.Children.Add(labels[i]);
            if (i == 4)
            {
                updateDot.HorizontalAlignment = HorizontalAlignment.Right;
                line.Children.Add(updateDot);
            }
            button.Content = line;
            AutomationProperties.SetName(button, name);
            ToolTipService.SetToolTip(button, name);
            Nav.Children.Add(button);
            buttons[i] = button;
        }
        for (int i = 0; i < 7; i++) Preview.ColumnDefinitions.Add(new ColumnDefinition());
        ApiKey.Password = Settings.ApiKey;
        Version.Text = $"版本 {owner.Data.Version}";
        frame.ThemeChanged += () =>
        {
            PaintNavigation();
            RefreshAppearance();
            RefreshSources();
            RefreshFeatures();
        };
        frame.Hidden += () =>
        {
            ZonePicker.Hide();
            SetKeyVisibility(false);
        };
        Root.SizeChanged += (_, e) =>
        {
            bool compact = e.NewSize.Width < 560;
            Sidebar.Width = new GridLength(compact ? 66 : 150);
            BrandTitle.Visibility = VisibleIf(!compact);
            int padding = compact ? 12 : 22;
            PageBody.Padding = new Thickness(padding, 4, padding, 6);
            for (int i = 0; i < buttons.Length; i++)
            {
                icons[i].HorizontalAlignment = compact ? HorizontalAlignment.Center : HorizontalAlignment.Left;
                labels[i].Visibility = VisibleIf(!compact);
            }
        };
    }

    internal void Show(System.Drawing.Point anchor, bool subscriptions)
    {
        RefreshSettings();
        SelectPage(subscriptions ? 1 : page);
        frame.Show(anchor, 580, 460);
    }

    private void RefreshSettings()
    {
        frame.Apply(Settings);
        ZonePicker.FlyoutPresenterStyle = frame.PickerStyle();
        RefreshAppearance();
        RefreshDate();
        RefreshSources();
        RefreshUpdate();
        RefreshFeatures();
    }

    internal void Hide() => frame.Hide();

    private void SelectPage(int index)
    {
        page = index;
        SetKeyVisibility(false);
        PaintNavigation();
        if (page == 3) ReadStartup();
        PageScroll.ChangeView(null, 0, null, true);
    }

    private void PaintNavigation()
    {
        PageTitle.Text = Pages[page].Name;
        ActivePage.Translation = new System.Numerics.Vector3(0, page * 45, 0);
        SetFootnote("");
        for (int i = 0; i < buttons.Length; i++)
        {
            panels[i].Visibility = VisibleIf(i == page);
            icons[i].Stroke = frame[i == page ? "Purple" : "Muted"];
            buttons[i].Foreground = frame[i == page ? "Purple" : "Ink"];
            buttons[i].FontWeight = i == page ? FontWeights.SemiBold : FontWeights.Normal;
        }
    }

    private void Navigate(object sender, KeyRoutedEventArgs e)
    {
        int next = MoveFocus(buttons, e.Key);
        if (next < 0) return;
        e.Handled = true;
        SelectPage(next);
    }

    private void ClosePanel(object sender, RoutedEventArgs e) => Close();

    private void SetFootnote(string error)
    {
        bool loaded = owner.ConfigError.Length == 0;
        RetryConfig.Visibility = VisibleIf(!loaded);
        ApiKey.IsEnabled = RevealButton.IsEnabled = ClearKeyButton.IsEnabled = SaveKeyButton.IsEnabled = loaded;
        if (error.Length == 0) error = owner.ConfigError;
        Footnote.Foreground = frame[error.Length == 0 ? "Muted" : "Red"];
        Footnote.Text = error.Length > 0 ? error : page == 4
            ? "github.com/Xunzi229/opencalendar" : $"OpenCalendar · {owner.Data.Version}";
    }

    private void ReloadConfig(object sender, RoutedEventArgs e)
    {
        owner.RetryPreferences();
        ApiKey.Password = Settings.ApiKey;
        RefreshSettings();
        SetFootnote("");
    }

    private bool Save(Preferences next)
    {
        if (owner.ConfigError.Length > 0)
        {
            RefreshAppearance();
            return false;
        }
        try { owner.Save(next); }
        catch (Exception ex) when (ex is IOException or UnauthorizedAccessException)
        {
            SetFootnote("保存失败，请检查本地存储后重试");
            RefreshAppearance();
            return false;
        }
        SetFootnote("");
        return true;
    }

    private void RefreshAppearance()
    {
        binding = true;
        Lunar.IsOn = Settings.Lunar;
        Holidays.IsOn = Settings.Holidays;
        Badges.IsEnabled = Settings.Holidays;
        Badges.IsOn = Settings.Holidays && Settings.Badges;
        BadgeHint.Text = Settings.Holidays ? "以「休」「班」区分放假和调休补班" : "请先在「节日订阅」中启用法定节假日";
        AutoCheck.IsOn = Settings.AutoCheckUpdates;
        binding = false;
        foreach (var button in new[] { Sunday, Monday })
        {
            bool active = (button == Monday) == Settings.MondayFirst;
            button.Foreground = frame[active ? "Purple" : "Muted"];
            button.Background = active ? frame["Card"] : new SolidColorBrush(Colors.Transparent);
        }
        var date = new DateOnly(2026, 2, 11);
        var month = CalendarCore.Month(date, date, date, Settings, preview: true);
        int start = Array.FindIndex(month.Days, day => day.Date == date) / 7 * 7;
        Preview.Children.Clear();
        for (int i = 0; i < 7; i++)
        {
            var day = month.Days[start + i];
            var cell = new StackPanel { Spacing = 5 };
            cell.Children.Add(Weekday(month.Weekdays[i], frame));
            cell.Children.Add(DayTile(day, day.Date == date, false, Settings, frame));
            Grid.SetColumn(cell, i);
            Preview.Children.Add(cell);
        }
        PaintSwatches();
    }

    private void ChooseWeek(object sender, RoutedEventArgs e)
    {
        if (Save(Settings with { MondayFirst = ReferenceEquals(sender, Monday) })) RefreshAppearance();
    }

    private void PreferenceChanged(object sender, RoutedEventArgs e)
    {
        if (binding) return;
        var next = ReferenceEquals(sender, Lunar) ? Settings with { Lunar = Lunar.IsOn }
            : ReferenceEquals(sender, Badges) ? Settings with { Badges = Badges.IsOn }
            : ReferenceEquals(sender, Holidays) ? Settings with { Holidays = Holidays.IsOn }
            : Settings with { AutoCheckUpdates = AutoCheck.IsOn };
        if (Save(next)) RefreshAppearance();
    }

    private void PaintSwatches()
    {
        Swatches.Children.Clear();
        foreach (int index in new[] { 1, 2, 3, 4, 5, 0 })
        {
            var (name, hex) = Preferences.Colors[index];
            Brush fill = hex.Length > 0 ? new SolidColorBrush(PopupFrame.ColorOf(hex))
                : Gradient("#ffffff", "#c9e6ff", "#ded9ff", "#bdf4f1");
            var swatch = ColorButton(name, fill, Settings.CustomColor.Length == 0 && Settings.Palette == index, 24);
            swatch.Click += (_, _) => ChangeColor(index, "");
            Swatches.Children.Add(swatch);
        }
        var custom = ColorButton("自定义底色", Gradient("#ff7185", "#ffdc66", "#57d7af", "#61baff", "#9d76ff"),
            Settings.CustomColor.Length > 0, 24);
        custom.Click += (_, _) =>
        {
            var chooser = new ColorPicker
            {
                IsAlphaEnabled = false, Color = Settings.Background.Length > 0 ? PopupFrame.ColorOf(Settings.Background) : Colors.White,
                IsMoreButtonVisible = true, IsColorChannelTextInputVisible = true
            };
            var flyout = new Flyout { FlyoutPresenterStyle = frame.PickerStyle() };
            var body = new StackPanel { Spacing = 5, MaxHeight = 408 };
            body.Children.Add(new ScrollViewer { Content = chooser, MaxHeight = 348 });
            var apply = ButtonFor("应用", () =>
            {
                var c = chooser.Color;
                flyout.Hide();
                var hex = $"#{c.R:x2}{c.G:x2}{c.B:x2}";
                var index = Array.FindIndex(Preferences.Colors, item => item.Value == hex);
                ChangeColor(Math.Max(0, index), index < 0 ? hex : "");
            }, "Primary");
            apply.HorizontalAlignment = HorizontalAlignment.Right;
            body.Children.Add(apply);
            flyout.Content = body;
            flyout.ShowAt(custom);
        };
        Swatches.Children.Add(custom);
    }

    private static Brush Gradient(params string[] colors)
    {
        var fill = new LinearGradientBrush { EndPoint = new Point(1, 1) };
        for (int i = 0; i < colors.Length; i++)
            fill.GradientStops.Add(new GradientStop { Color = PopupFrame.ColorOf(colors[i]), Offset = i / (colors.Length - 1d) });
        return fill;
    }

    private Button ColorButton(string name, Brush fill, bool selected, int size)
    {
        var color = new Button
        {
            Style = Resource("Pill"), Height = size + 6, Width = size + 6, Padding = new Thickness(0),
            BorderBrush = selected ? frame["Purple"] : null, BorderThickness = new Thickness(2),
            Content = new Border
            {
                Width = size, Height = size, CornerRadius = new CornerRadius(size / 2d), Background = fill,
                BorderBrush = frame["Divider"], BorderThickness = new Thickness(1)
            }
        };
        AutomationProperties.SetName(color, name + (selected ? "，已选择" : ""));
        ToolTipService.SetToolTip(color, name);
        return color;
    }

    private void ChangeColor(int index, string custom)
    {
        if (!Save(Settings with { Palette = index, CustomColor = custom })) return;
        frame.Apply(Settings);
        ZonePicker.FlyoutPresenterStyle = frame.PickerStyle();
        PaintSwatches();
    }

    internal void RefreshDate()
    {
        BrandDay.Text = AboutDay.Text = owner.Clock.Date.Day.ToString();
        BrandWeek.Text = AboutWeek.Text = owner.Clock.Weekday;
        ZoneName.Text = Settings.TimeZone.Length == 0 ? "跟随系统"
            : CalendarCore.Zones(Settings.TimeZone).FirstOrDefault(item => item.ZoneId == Settings.TimeZone)?.Label ?? Settings.TimeZone;
        ZoneOffset.Text = owner.Clock.Offset;
        ToolTipService.SetToolTip(ZoneButton, Settings.TimeZone.Length == 0 ? "跟随系统" : Settings.TimeZone);
    }

    private void OpenZones(object? sender, object args)
    {
        ZoneSearch.Text = "";
        FilterZones();
        ZoneSearch.Focus(FocusState.Programmatic);
    }

    private void SearchZones(object sender, TextChangedEventArgs e) => FilterZones();

    private void FilterZones()
    {
        zones = CalendarCore.Zones(ZoneSearch.Text);
        ZoneList.ItemsSource = zones.Select(item => item.ToString()).ToArray();
        ZoneEmpty.Visibility = VisibleIf(zones.Length == 0);
        int index = ZoneSearch.Text.Length == 0 ? Array.FindIndex(zones, item => item.ZoneId == Settings.TimeZone) : 0;
        if (zones.Length > 0) FocusZone(Math.Max(0, index));
    }

    private void FocusZone(int index)
    {
        ZoneList.SelectedIndex = index;
        ZoneList.ScrollIntoView(ZoneList.SelectedItem);
    }

    private void ZoneKey(object sender, KeyRoutedEventArgs e)
    {
        if (zones.Length == 0) return;
        if (e.Key == VirtualKey.Enter) ChangeZone(ZoneList.SelectedIndex);
        else if (e.Key is VirtualKey.Up or VirtualKey.Down)
            FocusZone(Math.Clamp(ZoneList.SelectedIndex + (e.Key == VirtualKey.Up ? -1 : 1), 0, zones.Length - 1));
        else return;
        e.Handled = true;
    }

    private void PickZone(object sender, ItemClickEventArgs e) => ChangeZone(ZoneList.Items.IndexOf(e.ClickedItem));

    private void ChangeZone(int index)
    {
        ZonePicker.Hide();
        if (!Save(Settings with { TimeZone = zones[index].ZoneId })) return;
        RefreshDate();
        RefreshSources();
    }

    private void SetKeyVisibility(bool visible)
    {
        ApiKey.PasswordRevealMode = visible ? PasswordRevealMode.Visible : PasswordRevealMode.Hidden;
        Eye.Glyph = visible ? "\uED1A" : "\uE7B3";
        AutomationProperties.SetName(RevealButton, visible ? "隐藏密钥" : "显示密钥");
    }

    private void RevealKey(object sender, RoutedEventArgs e) => SetKeyVisibility(ApiKey.PasswordRevealMode == PasswordRevealMode.Hidden);
    private void KeyChanged(object sender, RoutedEventArgs e) => KeyMessage.Visibility = Visibility.Collapsed;
    private void ClearKey(object sender, RoutedEventArgs e) => StoreKey("");
    private void SaveKey(object sender, RoutedEventArgs e) => StoreKey(ApiKey.Password.Trim());

    private void KeyEnter(object sender, KeyRoutedEventArgs e)
    {
        if (e.Key != VirtualKey.Enter) return;
        e.Handled = true;
        SaveKey(sender, e);
    }

    private void StoreKey(string value)
    {
        if (!Save(Settings with { ApiKey = value })) return;
        ApiKey.Password = value;
        SetKeyVisibility(false);
        KeyMessage.Text = value.Length > 0 ? "TianAPI Key 已保存" : "TianAPI Key 已清除";
        KeyMessage.Visibility = Visibility.Visible;
    }

    private void ChangeStartup(object sender, RoutedEventArgs e)
    {
        if (!binding) ReadStartup(Startup.IsOn);
    }

    private void RetryStartup(object sender, RoutedEventArgs e) => ReadStartup();

    private void ReadStartup(bool? update = null)
    {
        bool? enabled = null;
        string error = "";
        if (update.HasValue)
        {
            try { Autostart.SetEnabled(update.Value); }
            catch (Exception ex) when (ex is IOException or UnauthorizedAccessException or System.Security.SecurityException)
            {
                error = "更新开机自动启动失败，请重试";
            }
        }
        try
        {
            enabled = Autostart.IsEnabled();
            if (update.HasValue && enabled != update) error = "系统启动项未更新，请重试";
        }
        catch (Exception ex) when (ex is IOException or InvalidDataException or UnauthorizedAccessException or System.Security.SecurityException)
        {
            error = "无法读取系统启动项，请重试";
        }
        binding = true;
        Startup.IsOn = enabled == true;
        Startup.IsEnabled = enabled.HasValue;
        binding = false;
        StartupDot.Background = frame[enabled == true ? "Green" : "Faded"];
        StartupStatus.Text = enabled switch { true => "已开启，下次登录时自动启动", false => "未开启", null => "启动状态未知" };
        StartupError.Visibility = VisibleIf(error.Length > 0);
        StartupFailure.Text = error;
    }

    private void RefreshFeatures()
    {
        Features.Children.Clear();
        (string Glyph, string Title, string Hint)[] entries =
        [
            ("LunarIcon", "农历月历", "公历与农历，一眼可见"), ("SubscriptionIcon", "节日订阅", "按地区或日历链接添加"),
            ("AlmanacIcon", "黄历宜忌", "按需连接黄历服务"), ("TrayIcon", "托盘常驻", "需要时，随手打开")
        ];
        for (int i = 0; i < entries.Length; i++)
        {
            var (glyph, title, hint) = entries[i];
            var feature = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
            feature.Children.Add(new IconPath { Style = Resource(glyph), Stroke = frame["Ink"] });
            var text = new StackPanel { Spacing = 2 };
            text.Children.Add(Label(title, 13, frame["Ink"], true));
            text.Children.Add(Label(hint, 11, frame["Muted"]));
            feature.Children.Add(text);
            Grid.SetColumn(feature, i % 2);
            Grid.SetRow(feature, i / 2);
            Features.Children.Add(feature);
        }
    }

    internal void RefreshUpdate()
    {
        var update = owner.Data.Update;
        updateDot.Visibility = VisibleIf(update.Available);
        UpdateStatus.Text = owner.Checking ? "正在检查更新…" : update.Available ? $"发现新版本 {update.Latest}"
            : update.Failed ? "检查更新失败" : update.Latest.Length > 0 ? "已是最新版本" : "软件更新";
        UpdateHint.Text = update.Failed ? "请检查网络连接后重试"
            : update.Available ? "下载后请先退出当前应用，正式版使用独立配置。"
            : update.Date.Length > 0 ? "上次检查 · " + update.Date : "从 GitHub 获取最新正式版";
        Check.Content = owner.Checking ? "检查中…" : update.Available ? "下载桌面正式版" : update.Failed ? "重新检查" : "检查更新";
        Check.IsEnabled = Recheck.IsEnabled = !owner.Checking;
        UpdateLinks.Visibility = VisibleIf(update.ReleaseUrl.Length > 0);
        Recheck.Visibility = VisibleIf(update.Available);
    }

    private void UpdateAction(object sender, RoutedEventArgs e)
    {
        if (owner.Data.Update.Available) Launch(owner.Data.Update.DownloadUrl);
        else CheckAgain(sender, e);
    }

    private void OpenRelease(object sender, RoutedEventArgs e) => Launch(owner.Data.Update.ReleaseUrl);

    private void CheckAgain(object sender, RoutedEventArgs e)
    {
        UpdateError.Visibility = Visibility.Collapsed;
        owner.CheckUpdate(true);
    }

    private async void Launch(string url)
    {
        try { UpdateError.Visibility = VisibleIf(!await Launcher.LaunchUriAsync(new Uri(url))); }
        catch (Exception) { UpdateError.Visibility = Visibility.Visible; }
    }

    private void DragHeader(object sender, PointerRoutedEventArgs e)
    {
        if (!e.GetCurrentPoint(Root).Properties.IsLeftButtonPressed) return;
        ReleaseCapture();
        SendMessage(WinRT.Interop.WindowNative.GetWindowHandle(this), 0x00A1, 2, 0);
    }

    [DllImport("user32.dll")]
    private static extern bool ReleaseCapture();
    [DllImport("user32.dll")]
    private static extern IntPtr SendMessage(IntPtr handle, uint message, IntPtr param, IntPtr data);
}
