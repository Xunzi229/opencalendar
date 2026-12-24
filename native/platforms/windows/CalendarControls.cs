using Microsoft.UI;
using Microsoft.UI.Text;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;
using Windows.Foundation;
using Windows.UI;

namespace OpenCalendar;

internal static class CalendarControls
{
    public static Style Resource(string name) => (Style)Application.Current.Resources[name];
    public static Visibility VisibleIf(bool visible) => visible ? Visibility.Visible : Visibility.Collapsed;

    public static Button ButtonFor(string text, Action click, string style = "Pill")
    {
        var button = new Button { Content = text, Style = Resource(style) };
        button.Click += (_, _) => click();
        return button;
    }

    public static TextBlock Label(string text, double size, Brush color, bool bold = false) => new()
    {
        Text = text, FontSize = size, Foreground = color, FontWeight = bold ? FontWeights.SemiBold : FontWeights.Normal,
        TextTrimming = TextTrimming.CharacterEllipsis, VerticalAlignment = VerticalAlignment.Center
    };

    public static Border Dot(string color, int size) => new()
    {
        Width = size, Height = size, CornerRadius = new CornerRadius(size / 2d),
        Background = new SolidColorBrush(PopupFrame.ColorOf(color)), VerticalAlignment = VerticalAlignment.Center
    };

    public static TextBlock Weekday(string text, PopupFrame theme)
    {
        var label = Label(text, 12, theme[text is "周日" or "周六" ? "Red" : "Muted"]);
        label.HorizontalAlignment = HorizontalAlignment.Center;
        return label;
    }

    public static Grid DayTile(CalendarDay day, bool today, bool chosen, Preferences settings, PopupFrame theme)
    {
        var color = today ? new SolidColorBrush(Colors.White)
            : chosen ? theme["Red"] : !day.InMonth ? theme["Faded"] : theme[day.Badge == "休" ? "Red" : "Ink"];
        var lines = new StackPanel { VerticalAlignment = VerticalAlignment.Center };
        var number = Label(day.Day.ToString(), 17, color, true);
        number.TextAlignment = TextAlignment.Center;
        number.LineHeight = 20;
        lines.Children.Add(number);
        if (settings.Lunar)
        {
            var lunar = Label(day.Label, 11, today || chosen || !day.InMonth || day.Badge == "休" ? color : theme["Muted"]);
            lunar.TextAlignment = TextAlignment.Center;
            lunar.LineHeight = 15;
            lines.Children.Add(lunar);
        }
        var tile = new Grid { Width = 44, Height = 44 };
        var circle = new Border { Child = lines, CornerRadius = new CornerRadius(22) };
        if (today)
        {
            var fill = new RadialGradientBrush
            {
                Center = new Point(.28, .14), GradientOrigin = new Point(.28, .14), RadiusX = 1, RadiusY = 1
            };
            fill.GradientStops.Add(new GradientStop { Color = PopupFrame.ColorOf("#f43f51") });
            fill.GradientStops.Add(new GradientStop { Color = PopupFrame.ColorOf("#cd1539"), Offset = .7 });
            fill.GradientStops.Add(new GradientStop { Color = PopupFrame.ColorOf("#ed3753"), Offset = 1 });
            circle.Background = fill;
            circle.BorderBrush = new SolidColorBrush(Color.FromArgb(120, 255, 255, 255));
            circle.BorderThickness = new Thickness(0, 1, 0, 1);
            circle.Shadow = new ThemeShadow();
            circle.Translation = new System.Numerics.Vector3(0, 0, 7);
        }
        else if (chosen)
        {
            circle.Background = theme["Card"];
            circle.BorderBrush = theme["Red"];
            circle.BorderThickness = new Thickness(1.5);
        }
        tile.Children.Add(circle);
        if (settings.Badges && day.Badge.Length > 0)
        {
            var badge = Label(day.Badge, 10, theme[day.Badge == "休" ? "Red" : "Muted"]);
            badge.TextAlignment = TextAlignment.Center;
            tile.Children.Add(new Border
            {
                Child = badge, CornerRadius = new CornerRadius(5), Width = 14, Height = 14,
                Margin = new Thickness(0, 0, -3, 0), VerticalAlignment = VerticalAlignment.Top,
                HorizontalAlignment = HorizontalAlignment.Right,
                Background = theme[today || chosen ? "Surface" : day.Badge == "休" ? "SoftRed" : "Soft"]
            });
        }
        return tile;
    }

    public static int MoveFocus(Button[] buttons, Windows.System.VirtualKey key)
    {
        var index = Array.FindIndex(buttons, item => item.FocusState != FocusState.Unfocused);
        int next = key switch
        {
            Windows.System.VirtualKey.Up => index <= 0 ? buttons.Length - 1 : index - 1,
            Windows.System.VirtualKey.Down => (index + 1) % buttons.Length,
            Windows.System.VirtualKey.Home => 0,
            Windows.System.VirtualKey.End => buttons.Length - 1,
            _ => -1
        };
        if (next >= 0) buttons[next].Focus(FocusState.Keyboard);
        return next;
    }
}
