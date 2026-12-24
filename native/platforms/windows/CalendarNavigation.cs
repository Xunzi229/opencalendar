using System.Globalization;
using Microsoft.UI.Text;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Controls.Primitives;
using Microsoft.UI.Xaml.Input;
using Windows.System;
using static OpenCalendar.CalendarControls;

namespace OpenCalendar;

public sealed partial class MainWindow
{
    private static DateOnly First(DateOnly date) => new(date.Year, date.Month, 1);

    private void SetStatus(string text)
    {
        Status.Text = text;
        StatusStrip.Visibility = VisibleIf(text.Length > 0);
    }

    private void Select(DateOnly date)
    {
        selected = date;
        ChangeMonth(First(date));
        LoadAlmanac();
    }

    private void ChangeMonth(DateOnly date)
    {
        view = date;
        holiday = "";
        SetStatus("");
        Draw();
    }

    private void ChangeYear(int year)
    {
        view = new DateOnly(year, view.Month, 1);
        if (holiday.Length == 0) Draw();
        else JumpToHoliday(CalendarCore.Month(Clock.Date, selected, view, Settings).Holidays.First(item => item.Label == holiday));
    }

    private void JumpToHoliday(Holiday item)
    {
        holiday = item.Label;
        if (item.StartDate.Length == 0)
        {
            SetStatus("当前年份暂无该节假日数据");
            Draw();
            return;
        }
        selected = DateOnly.ParseExact(item.StartDate, "yyyy-MM-dd", CultureInfo.InvariantCulture);
        view = First(selected);
        SetStatus(item.Status);
        Draw();
        LoadAlmanac();
    }

    private void PreviousMonth(object sender, RoutedEventArgs e) => ChangeMonth(view.AddMonths(-1));
    private void NextMonth(object sender, RoutedEventArgs e) => ChangeMonth(view.AddMonths(1));
    private void GoToday(object sender, RoutedEventArgs e) => Select(Clock.Date);
    private void OpenPreferences(object sender, RoutedEventArgs e) => OpenSettings(false);

    private void NavigateDay(int current, KeyRoutedEventArgs e)
    {
        int delta = e.Key switch
        {
            VirtualKey.Left => -1, VirtualKey.Right => 1, VirtualKey.Up => -7, VirtualKey.Down => 7, _ => 0
        };
        if (delta == 0) return;
        e.Handled = true;
        int next = current + delta;
        if (next < 0 || next >= cells.Length || !cells[next].IsEnabled) return;
        cells[next].IsTabStop = true;
        cells[next].Focus(FocusState.Keyboard);
        cells[current].IsTabStop = false;
    }

    private void OpenPicker(FrameworkElement anchor, FrameworkElement content, bool above = false)
    {
        content.RequestedTheme = Root.ActualTheme;
        picker = new Flyout
        {
            Content = content,
            FlyoutPresenterStyle = frame.PickerStyle(),
            Placement = above ? FlyoutPlacementMode.TopEdgeAlignedLeft : FlyoutPlacementMode.BottomEdgeAlignedLeft
        };
        picker.ShowAt(anchor);
    }

    private Button Option(string label, bool active, Action choose)
    {
        var item = ButtonFor(label, () => { picker?.Hide(); choose(); });
        item.Height = 30;
        item.HorizontalAlignment = HorizontalAlignment.Stretch;
        if (active)
        {
            item.Foreground = frame["Red"];
            item.Background = frame["SoftRed"];
            item.FontWeight = FontWeights.SemiBold;
        }
        return item;
    }

    private void OpenYears(object sender, RoutedEventArgs e)
    {
        var list = new StackPanel();
        foreach (int year in Enumerable.Range(1901, 199))
            list.Children.Add(Option($"{year}年", year == view.Year, () => ChangeYear(year)));
        var scroll = new ScrollViewer { Width = 104, Height = 248, Content = list };
        scroll.Loaded += (_, _) => scroll.ChangeView(null, Math.Max(0, (view.Year - 1901) * 30 - 109), null, true);
        OpenPicker(YearButton, scroll);
    }

    private void OpenMonths(object sender, RoutedEventArgs e)
    {
        var grid = new Grid { Width = 174, ColumnSpacing = 2, RowSpacing = 2 };
        for (int i = 0; i < 3; i++) grid.ColumnDefinitions.Add(new ColumnDefinition());
        for (int i = 0; i < 4; i++) grid.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        foreach (int number in Enumerable.Range(1, 12))
        {
            var item = Option($"{number}月", number == view.Month, () => ChangeMonth(new DateOnly(view.Year, number, 1)));
            Grid.SetColumn(item, (number - 1) % 3);
            Grid.SetRow(item, (number - 1) / 3);
            grid.Children.Add(item);
        }
        OpenPicker(MonthButton, grid);
    }

    private void OpenHolidays(object sender, RoutedEventArgs e)
    {
        var list = new StackPanel { Width = 104 };
        list.Children.Add(Option("假期", holiday.Length == 0, () => ChangeMonth(view)));
        foreach (var item in month.Holidays)
        {
            var choice = Option(item.Label, holiday == item.Label, () => JumpToHoliday(item));
            choice.IsEnabled = item.StartDate.Length > 0;
            list.Children.Add(choice);
        }
        OpenPicker(HolidayButton, list, true);
    }

    private void OpenSubscriptions(object sender, RoutedEventArgs e)
    {
        if (!month.HasSubscriptions)
        {
            OpenSettings(true);
            return;
        }
        var header = new Grid
        {
            Padding = new Thickness(6, 0, 6, 5), BorderBrush = frame["Divider"], BorderThickness = new Thickness(0, 0, 0, 1)
        };
        header.Children.Add(Label($"{view.Month} 月订阅 · {month.MonthEvents.Length} 项", 12, frame["Ink"], true));
        var manage = ButtonFor("管理订阅", () => { picker?.Hide(); OpenSettings(true); }, "Link");
        manage.HorizontalAlignment = HorizontalAlignment.Right;
        header.Children.Add(manage);
        var list = new StackPanel { Spacing = 2 };
        if (month.SubscriptionError)
            list.Children.Add(Label("部分日历更新失败，正显示缓存。可在管理订阅中重试。", 12, frame["Muted"]));
        if (month.MonthEvents.Length == 0)
            list.Children.Add(Label(month.HasEnabledSubscriptions ? "本月没有订阅节日" : "所有订阅均已隐藏", 12, frame["Muted"]));
        foreach (var entry in month.MonthEvents)
        {
            var item = Option(entry.Title, false, () => Select(entry.JumpDate));
            item.Height = double.NaN;
            item.MinHeight = 35;
            item.Padding = new Thickness(6, 4, 6, 4);
            item.Content = EventRow(entry.Color, entry.Title, entry.Name, entry.JumpDate);
            item.HorizontalContentAlignment = HorizontalAlignment.Stretch;
            ToolTipService.SetToolTip(item, $"{entry.Range} · {entry.Title} · {entry.Name}");
            list.Children.Add(item);
        }
        var panel = new StackPanel { Width = Root.ActualWidth - 46, Spacing = 5 };
        panel.Children.Add(header);
        panel.Children.Add(new ScrollViewer { MaxHeight = 196, Content = list });
        OpenPicker(Footer, panel, true);
    }
}
