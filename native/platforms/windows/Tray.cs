using System.Runtime.InteropServices;
using Microsoft.UI;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;
using Windows.System;
using Drawing = System.Drawing;
using Drawing2D = System.Drawing.Drawing2D;
using Forms = System.Windows.Forms;
using IconPath = Microsoft.UI.Xaml.Shapes.Path;
using static OpenCalendar.CalendarControls;

namespace OpenCalendar;

internal sealed class Tray : IDisposable
{
    private readonly Forms.NotifyIcon icon = new();
    private readonly Window menu = new() { Title = "OpenCalendar" };
    private readonly PopupFrame frame;
    private readonly Button[] rows;
    public Drawing.Point Anchor { get; private set; }

    public Tray(MainWindow owner)
    {
        var root = new Grid { IsTabStop = true };
        menu.Content = root;
        frame = new PopupFrame(menu, root);
        var list = new StackPanel { Padding = new Thickness(8) };
        root.Children.Add(list);
        rows =
        [
            Item("显示日历", "CalendarIcon", owner.Reveal),
            Item("设置…", "GearIcon", () => owner.OpenSettings(false)),
            Item("退出 OpenCalendar", "PowerIcon", owner.Quit)
        ];
        list.Children.Add(rows[0]);
        list.Children.Add(rows[1]);
        list.Children.Add(new Border
        {
            Height = 1, Margin = new Thickness(12, 3, 12, 4),
            Background = new SolidColorBrush(Windows.UI.Color.FromArgb(45, 121, 137, 165))
        });
        list.Children.Add(rows[2]);
        root.PreviewKeyDown += (_, e) =>
        {
            if (e.Key is VirtualKey.Tab or VirtualKey.Escape)
            {
                frame.Hide();
                e.Handled = true;
            }
            else e.Handled = MoveFocus(rows, e.Key) >= 0;
        };
        root.PointerExited += (_, _) => root.Focus(FocusState.Programmatic);
        icon.MouseUp += (_, e) =>
        {
            Anchor = Forms.Cursor.Position;
            if (e.Button == Forms.MouseButtons.Left) owner.ToggleCalendar();
            else if (e.Button == Forms.MouseButtons.Right)
            {
                owner.HideWindows();
                frame.Apply(owner.Settings);
                frame.Show(Anchor, 228, 144);
                root.Focus(FocusState.Programmatic);
            }
        };
    }

    private Button Item(string name, string glyph, Action action)
    {
        var content = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 12 };
        var symbol = new IconPath { Style = Resource(glyph) };
        var iconBox = new Grid { Width = 19, Height = 19 };
        iconBox.Children.Add(symbol);
        if (glyph == "CalendarIcon")
        {
            var marker = Dot("#e5484d", 4);
            marker.Margin = new Thickness(0, 6, 0, 0);
            iconBox.Children.Add(marker);
        }
        content.Children.Add(iconBox);
        content.Children.Add(new TextBlock { Text = name, FontSize = 14, VerticalAlignment = VerticalAlignment.Center });
        var item = ButtonFor(name, () => { frame.Hide(); action(); });
        item.Content = content;
        item.Height = 40;
        item.Padding = new Thickness(14, 0, 14, 0);
        item.HorizontalAlignment = HorizontalAlignment.Stretch;
        item.HorizontalContentAlignment = HorizontalAlignment.Left;
        item.PointerEntered += (_, _) => item.Focus(FocusState.Pointer);
        item.GotFocus += (_, _) =>
        {
            item.Background = frame["Card"];
            symbol.Stroke = frame[glyph == "PowerIcon" ? "Red" : "Blue"];
            if (glyph == "PowerIcon") item.Foreground = frame["Red"];
        };
        item.LostFocus += (_, _) =>
        {
            item.ClearValue(Control.BackgroundProperty);
            item.ClearValue(Control.ForegroundProperty);
            symbol.ClearValue(IconPath.StrokeProperty);
        };
        return item;
    }

    public IconId Update(Clock clock, string background, bool dark)
    {
        using var bitmap = background.Length == 0 && !dark
            ? new Drawing.Bitmap(Path.Combine(AppContext.BaseDirectory, "dates", $"{clock.Date.Day}.png"))
            : DateImage(clock.Date.Day, background, dark);
        var handle = bitmap.GetHicon();
        var previous = icon.Icon;
        using var source = Drawing.Icon.FromHandle(handle);
        icon.Icon = (Drawing.Icon)source.Clone();
        DestroyIcon(handle);
        previous?.Dispose();
        icon.Text = clock.Tooltip;
        icon.Visible = true;
        return Win32Interop.GetIconIdFromIcon(icon.Icon.Handle);
    }

    private static Drawing.Bitmap DateImage(int day, string background, bool dark)
    {
        var bitmap = new Drawing.Bitmap(64, 64);
        using var canvas = Drawing.Graphics.FromImage(bitmap);
        using var path = new Drawing2D.GraphicsPath();
        for (int i = 0; i < 4; i++)
            path.AddArc(i is 1 or 2 ? 48 : 0, i >= 2 ? 48 : 0, 16, 16, 180 + i * 90, 90);
        path.CloseFigure();
        canvas.SetClip(path);
        if (background.Length == 0)
        {
            using var fill = new Drawing2D.LinearGradientBrush(new Drawing.Point(0, 0), new Drawing.Point(64, 64),
                Drawing.Color.FromArgb(67, 90, 120), Drawing.Color.FromArgb(25, 73, 79));
            fill.InterpolationColors = new Drawing2D.ColorBlend
            {
                Colors = [Drawing.Color.FromArgb(67, 90, 120), Drawing.Color.FromArgb(32, 54, 89),
                    Drawing.Color.FromArgb(52, 43, 88), Drawing.Color.FromArgb(25, 73, 79)],
                Positions = [0, .4f, .7f, 1]
            };
            canvas.FillPath(fill, path);
        }
        else
        {
            using var fill = new Drawing.SolidBrush(Drawing.ColorTranslator.FromHtml(background));
            canvas.FillPath(fill, path);
        }
        using var edge = new Drawing.Pen(Drawing.Color.FromArgb(dark ? 68 : 166, 255, 255, 255), 4);
        canvas.DrawPath(edge, path);
        using var strip = new Drawing.SolidBrush(Drawing.Color.FromArgb(229, 72, 77));
        canvas.FillRectangle(strip, 0, 0, 64, 10);
        using var font = new Drawing.Font("Arial", 50, Drawing.FontStyle.Bold, Drawing.GraphicsUnit.Pixel);
        using var format = new Drawing.StringFormat(Drawing.StringFormatFlags.NoWrap)
        {
            Alignment = Drawing.StringAlignment.Center, LineAlignment = Drawing.StringAlignment.Center
        };
        canvas.TextRenderingHint = Drawing.Text.TextRenderingHint.AntiAliasGridFit;
        canvas.DrawString(day.ToString(), font, dark ? Drawing.Brushes.White : Drawing.Brushes.Black, 32, 38, format);
        return bitmap;
    }

    public void Dispose()
    {
        icon.Visible = false;
        icon.Icon?.Dispose();
        icon.Dispose();
    }

    [DllImport("user32.dll")]
    private static extern bool DestroyIcon(IntPtr icon);
}
