using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Input;
using Microsoft.UI.Xaml.Media;
using Windows.Storage;
using Windows.Storage.Pickers;
using Windows.System;
using static OpenCalendar.CalendarControls;

namespace OpenCalendar;

public sealed partial class SettingsWindow
{
    private Subscription? editing;
    private string marker = "";
    private bool removing;

    internal void RefreshSources()
    {
        var data = owner.Data;
        SourceTitle.Text = data.Subscriptions.Length == 0 ? "Apple 节假日日历" : "我的订阅";
        SourceMessage.Text = data.SubscriptionError.Length > 0 ? data.SubscriptionError : "已显示的日历每天自动更新，不影响法定休班和假期倒计时。";
        SourceMessage.Foreground = frame[data.SubscriptionError.Length > 0 ? "Red" : "Muted"];
        Calendars.Children.Clear();
        var presets = data.Presets.Where(p => data.Subscriptions.All(item => item.Url != p.Url)).ToArray();
        if (data.Subscriptions.Length > 0)
        {
            var zone = TimeZoneInfo.TryFindSystemTimeZoneById(Settings.TimeZone, out var preferred)
                ? preferred : TimeZoneInfo.Local;
            Calendars.Children.Add(Group(data.Subscriptions.Select(item => SubscriptionRow(item, zone))));
            if (presets.Length > 0) Calendars.Children.Add(Label("Apple 节假日日历", 13, frame["Ink"], true));
        }
        var available = presets.Where(p => !Settings.RemovedAppleCalendarUrls.Contains(p.Url)).ToArray();
        var removed = presets.Except(available).ToArray();
        if (available.Length > 0) Calendars.Children.Add(Group(available.Select(p => PresetRow(p, false))));
        if (removed.Length > 0)
        {
            Calendars.Children.Add(new Expander
            {
                Header = $"已移除的预设（{removed.Length}）", HorizontalAlignment = HorizontalAlignment.Stretch,
                HorizontalContentAlignment = HorizontalAlignment.Stretch, Content = Group(removed.Select(p => PresetRow(p, true)))
            });
        }
        LocalName.Text = owner.IcsName.Length == 0 ? "本地日历" : owner.IcsName;
        RemoveLocal.Visibility = VisibleIf(owner.IcsName.Length > 0);
    }

    private Border Group(IEnumerable<Grid> rows)
    {
        var list = new StackPanel();
        foreach (var row in rows)
        {
            if (list.Children.Count > 0)
            {
                row.BorderThickness = new Thickness(0, 1, 0, 0);
                row.BorderBrush = frame["Divider"];
            }
            list.Children.Add(row);
        }
        return new Border { Style = Resource("Glass"), Padding = new Thickness(13, 0, 13, 0), Child = list };
    }

    private static Grid SourceRow(UIElement title, params FrameworkElement[] actions)
    {
        var row = new Grid { ColumnSpacing = 8, MinHeight = 41, Padding = new Thickness(0, 5, 0, 5) };
        row.ColumnDefinitions.Add(new ColumnDefinition());
        row.Children.Add(title);
        foreach (var action in actions)
        {
            Grid.SetColumn(action, row.ColumnDefinitions.Count);
            row.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
            row.Children.Add(action);
        }
        return row;
    }

    private Grid SubscriptionRow(Subscription item, TimeZoneInfo zone)
    {
        var info = new StackPanel { Margin = new Thickness(19, 0, 0, 0), VerticalAlignment = VerticalAlignment.Center };
        info.Children.Add(Label(item.Name, 13, frame[item.Enabled ? "Ink" : "Muted"]));
        ToolTipService.SetToolTip(info, item.Name);
        var updated = TimeZoneInfo.ConvertTime(DateTimeOffset.FromUnixTimeMilliseconds(item.UpdatedAt), zone);
        info.Children.Add(Label(item.Enabled ? $"{updated:M/d HH:mm} 更新" : "已隐藏，暂停自动更新", 11, frame["Muted"]));
        if (item.Error.Length > 0)
        {
            var warning = Label("更新失败，已保留缓存", 11, frame["Red"]);
            ToolTipService.SetToolTip(warning, item.Error);
            info.Children.Add(warning);
        }
        var refresh = SourceAction("刷新", "\uE72C", item.Name, () => ChangeSource("refresh", new { item.Url }, "已更新订阅"));
        var edit = SourceAction("编辑", "\uE70F", item.Name, () => Edit(item));
        var toggle = new ToggleSwitch { IsOn = item.Enabled, Style = Resource("Switch") };
        AutomationProperties.SetName(toggle, $"显示{item.Name}");
        ToolTipService.SetToolTip(toggle, item.Enabled ? "隐藏并暂停自动更新" : "显示并恢复自动更新");
        toggle.Toggled += (_, _) => ChangeSource("edit", new { item.Url, item.Name, item.Color, enabled = toggle.IsOn }, "");
        var row = SourceRow(info, refresh, edit, toggle);
        var dot = Dot(item.Color, 10);
        dot.Opacity = item.Enabled ? 1 : .45;
        dot.HorizontalAlignment = HorizontalAlignment.Left;
        row.Children.Add(dot);
        return row;
    }

    private static Button SourceAction(string text, string glyph, string name, Action perform)
    {
        var button = ButtonFor(text, perform, "Link");
        var label = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 4 };
        label.Children.Add(new FontIcon { Glyph = glyph, FontSize = 12 });
        label.Children.Add(new TextBlock { Text = text, FontSize = 12 });
        button.Content = label;
        AutomationProperties.SetName(button, text + name);
        return button;
    }

    private Grid PresetRow(Preset preset, bool removed)
    {
        var title = Label(preset.Name, 13, frame["Ink"]);
        var hide = ButtonFor(removed ? "恢复" : "移除", () =>
        {
            var urls = Settings.RemovedAppleCalendarUrls;
            if (Save(Settings with
                {
                    RemovedAppleCalendarUrls = removed ? urls.Where(url => url != preset.Url).ToArray() : [.. urls, preset.Url]
                })) RefreshSources();
        }, "Link");
        AutomationProperties.SetName(hide, $"{hide.Content}{preset.Name}预设");
        if (removed) return SourceRow(title, hide);
        title.Margin = new Thickness(19, 0, 0, 0);
        var add = ButtonFor("＋ 订阅", () => ChangeSource("add", preset, $"已添加{preset.Name}"), "Link");
        AutomationProperties.SetName(add, $"订阅{preset.Name}");
        add.Background = frame["Soft"];
        add.Padding = new Thickness(10, 0, 10, 0);
        hide.Foreground = frame["Muted"];
        var row = SourceRow(title, add, hide);
        var dot = Dot(preset.Color, 10);
        dot.HorizontalAlignment = HorizontalAlignment.Left;
        row.Children.Add(dot);
        return row;
    }

    private void NewSubscription(object sender, RoutedEventArgs e) => Edit(null);

    private void Edit(Subscription? item)
    {
        editing = item;
        Address.Text = "";
        SourceName.Text = item?.Name ?? "";
        SourceName.PlaceholderText = item == null ? "可选，默认使用订阅源名称" : "请输入日历名称";
        AddressLabel.Text = item == null ? "订阅地址" : "来源域名";
        Address.Visibility = VisibleIf(item == null);
        HostName.Visibility = VisibleIf(item != null);
        if (item != null) HostName.Text = new Uri(item.Url).Host;
        var data = owner.Data;
        PaintMarkers(item?.Color ?? data.Colors[data.Subscriptions.Length % data.Colors.Length].Value);
        SourceList.Visibility = Visibility.Collapsed;
        SourceEditor.Visibility = Visibility.Visible;
        ConfirmRemoval(false);
        PageScroll.ChangeView(null, 0, null, true);
        (item == null ? Address : SourceName).Focus(FocusState.Programmatic);
    }

    private void PaintMarkers(string selected)
    {
        marker = selected;
        SourceColors.Children.Clear();
        foreach (var color in owner.Data.Colors)
        {
            var swatch = ColorButton(color.Name, new SolidColorBrush(PopupFrame.ColorOf(color.Value)), color.Value == marker, 20);
            if (color.Value == marker)
                ((Border)swatch.Content).Child = new FontIcon
                {
                    Glyph = "\uE73E", FontSize = 11, Foreground = new SolidColorBrush(Microsoft.UI.Colors.White)
                };
            swatch.Click += (_, _) => PaintMarkers(color.Value);
            SourceColors.Children.Add(swatch);
        }
    }

    private void SourceInput(object sender, TextChangedEventArgs e) => UpdateSubmit();

    private void UpdateSubmit()
    {
        EditorError.Visibility = Visibility.Collapsed;
        SaveSource.IsEnabled = removing || !string.IsNullOrWhiteSpace(editing == null ? Address.Text : SourceName.Text);
    }

    private void ConfirmRemoval(bool value)
    {
        removing = value;
        EditorTitle.Text = removing ? "取消订阅" : editing == null ? "通过链接订阅" : "编辑订阅";
        SaveSource.Content = removing ? "确认移除" : editing == null ? "订阅" : "保存";
        SaveSource.Foreground = frame[removing ? "Red" : "ActionText"];
        SaveSource.Background = frame[removing ? "Card" : "Action"];
        CancelSource.Content = removing ? "返回" : "取消";
        RemoveSource.Visibility = VisibleIf(!removing && editing != null);
        RemovePrompt.Visibility = VisibleIf(removing);
        RemoveName.Text = editing?.Name ?? "";
        EditorHint.Visibility = VisibleIf(editing == null);
        Fields.Visibility = VisibleIf(!removing);
        UpdateSubmit();
    }

    private void AskRemove(object sender, RoutedEventArgs e) => ConfirmRemoval(true);

    private void CancelEdit(object sender, RoutedEventArgs e)
    {
        if (removing) ConfirmRemoval(false);
        else
        {
            SourceEditor.Visibility = Visibility.Collapsed;
            SourceList.Visibility = Visibility.Visible;
        }
    }

    private void SubmitWithEnter(object sender, KeyRoutedEventArgs e)
    {
        if (e.Key != VirtualKey.Enter || !SaveSource.IsEnabled) return;
        e.Handled = true;
        SubmitSource(sender, e);
    }

    private void SubmitSource(object sender, RoutedEventArgs e)
    {
        var name = SourceName.Text.Trim();
        if (editing == null) ChangeSource("add", new { url = Address.Text, name, color = marker }, "已添加订阅");
        else if (removing) ChangeSource("remove", new { editing.Url }, "已取消订阅");
        else ChangeSource("edit", new { editing.Url, name, color = marker, editing.Enabled }, "已保存更改");
    }

    private async void ChangeSource(string action, object parameters, string message)
    {
        bool editor = SourceEditor.Visibility == Visibility.Visible;
        SourceControls.IsEnabled = DoneButton.IsEnabled = CloseButton.IsEnabled = false;
        EditorError.Visibility = Visibility.Collapsed;
        if (editor) SaveSource.Content = action == "add" ? "正在读取…" : "保存中…";
        else SourceMessage.Text = action == "add" ? "正在读取…" : "更新中…";
        string error = "";
        try { await CalendarCore.Run<bool>(owner.Clock.Date, action, parameters); }
        catch (InvalidOperationException ex) { error = ex.Message; }
        SourceControls.IsEnabled = DoneButton.IsEnabled = CloseButton.IsEnabled = true;
        owner.ReloadSources();
        if (error.Length == 0)
        {
            SourceEditor.Visibility = Visibility.Collapsed;
            SourceList.Visibility = Visibility.Visible;
            if (message.Length > 0)
            {
                SourceMessage.Text = message;
                SourceMessage.Foreground = frame["Green"];
            }
        }
        else if (editor)
        {
            ConfirmRemoval(removing);
            EditorError.Text = error;
            EditorError.Visibility = Visibility.Visible;
        }
        else
        {
            SourceMessage.Text = error;
            SourceMessage.Foreground = frame["Red"];
        }
    }

    private async void ImportLocal(object sender, RoutedEventArgs e)
    {
        LocalMessage.Visibility = Visibility.Collapsed;
        frame.Modal = true;
        try
        {
            var picker = new FileOpenPicker();
            WinRT.Interop.InitializeWithWindow.Initialize(picker, WinRT.Interop.WindowNative.GetWindowHandle(this));
            picker.FileTypeFilter.Add(".ics");
            var file = await picker.PickSingleFileAsync();
            if (file == null) return;
            owner.LoadLocal(await FileIO.ReadTextAsync(file), file.Name);
            RefreshSources();
        }
        catch (Exception ex)
        {
            LocalMessage.Text = ex is InvalidOperationException ? ex.Message : "无法读取本地日历，请检查文件和访问权限。";
            LocalMessage.Visibility = Visibility.Visible;
        }
        finally { frame.Modal = false; }
    }

    private void ClearLocal(object sender, RoutedEventArgs e)
    {
        owner.LoadLocal("", "");
        LocalMessage.Visibility = Visibility.Collapsed;
        RefreshSources();
    }
}
