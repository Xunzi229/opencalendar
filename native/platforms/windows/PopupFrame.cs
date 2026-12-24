using System.Numerics;
using System.Runtime.InteropServices;
using Microsoft.UI;
using Microsoft.UI.Windowing;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Hosting;
using Microsoft.UI.Xaml.Media;
using Windows.Foundation;
using Windows.Graphics;
using Windows.UI;
using Windows.UI.ViewManagement;
using ScreenPoint = System.Drawing.Point;

namespace OpenCalendar;

internal sealed class PopupFrame
{
    private readonly Window window;
    private readonly Grid root;
    private readonly IntPtr handle;
    private readonly UISettings system = new();
    private readonly Grid tints = new() { IsHitTestVisible = false };
    private readonly RadialGradientBrush light = new();
    private ScreenPoint anchor;
    private double width, height;
    private string background = "";

    public bool Modal { get; set; }
    public long HiddenAt { get; private set; }
    public bool Dark => root.ActualTheme == ElementTheme.Dark;
    public bool Animate => system.AnimationsEnabled;
    public bool Visible => window.AppWindow.IsVisible;
    public event Action? Hidden;
    public event Action? ThemeChanged;
    public Brush this[string key]
    {
        get
        {
            var dictionaries = Application.Current.Resources.ThemeDictionaries;
            var colors = (ResourceDictionary)dictionaries[Dark ? "Default" : "Light"];
            return (Brush)colors[key];
        }
    }

    public PopupFrame(Window window, Grid root)
    {
        this.window = window;
        this.root = root;
        handle = WinRT.Interop.WindowNative.GetWindowHandle(window);
        window.AppWindow.SetIcon(Path.Combine(AppContext.BaseDirectory, "calendar.ico"));
        window.AppWindow.IsShownInSwitchers = window is MainWindow;
        var presenter = (OverlappedPresenter)window.AppWindow.Presenter;
        presenter.IsResizable = presenter.IsMinimizable = presenter.IsMaximizable = false;
        presenter.IsAlwaysOnTop = true;
        presenter.SetBorderAndTitleBar(false, false);

        root.Children.Insert(0, tints);
        root.Children.Insert(1, new Border { Background = light, IsHitTestVisible = false });
        root.Children.Add(new Border
        {
            BorderBrush = new SolidColorBrush(Color.FromArgb(94, 255, 255, 255)),
            BorderThickness = new Thickness(1), CornerRadius = new CornerRadius(28), IsHitTestVisible = false
        });
        root.SizeChanged += (_, e) =>
        {
            light.RadiusX = 165 / e.NewSize.Width;
            light.RadiusY = 130 / e.NewSize.Height;
        };
        root.PointerMoved += (_, e) =>
        {
            if (!Animate) return;
            var p = e.GetCurrentPoint(root).Position;
            light.Center = light.GradientOrigin = new Point(p.X / root.ActualWidth, p.Y / root.ActualHeight);
        };
        root.PointerExited += (_, _) => ResetLight();
        root.ActualThemeChanged += (_, _) =>
        {
            Paint();
            ThemeChanged?.Invoke();
        };
        window.Activated += (_, e) =>
        {
            if (e.WindowActivationState == WindowActivationState.Deactivated && !Modal && GetForegroundWindow() != handle)
                Hide();
        };
        window.AppWindow.Closing += (_, e) =>
        {
            if (window is SettingsWindow) return;
            e.Cancel = true;
            Hide();
        };
    }

    public void Apply(Preferences settings)
    {
        background = settings.Background;
        root.RequestedTheme = background.Length == 0 ? ElementTheme.Default
            : IsDark(ColorOf(background)) ? ElementTheme.Dark : ElementTheme.Light;
        Paint();
    }

    private void Paint()
    {
        tints.Children.Clear();
        if (background.Length > 0) root.Background = new SolidColorBrush(ColorOf(background));
        else
        {
            root.Background = new SolidColorBrush(ColorOf(Dark ? "#1c202a" : "#eef2f8"));
            AddTint(.96, 1.08, .71, Dark ? "#21afaf" : "#7be8e5", Dark ? 66 : 107);
            AddTint(0, 1, .82, Dark ? "#7450dc" : "#a697ff", Dark ? 107 : 110);
            AddTint(.95, -.06, .77, Dark ? "#226bcc" : "#82caff", Dark ? 130 : 120);
        }
        light.GradientStops.Clear();
        light.GradientStops.Add(new GradientStop { Color = Color.FromArgb(Dark ? (byte)26 : (byte)158, 255, 255, 255) });
        light.GradientStops.Add(new GradientStop { Color = Colors.Transparent, Offset = 1 });
    }

    public Style PickerStyle()
    {
        var style = CalendarControls.Resource("Picker");
        if (background.Length == 0) return style;
        var tinted = new Style(typeof(FlyoutPresenter)) { BasedOn = style };
        tinted.Setters.Add(new Setter(Control.BackgroundProperty, root.Background));
        return tinted;
    }

    private void AddTint(double x, double y, double radius, string hex, int alpha)
    {
        var color = ColorOf(hex);
        color.A = (byte)alpha;
        var center = new Point(x, y);
        var tint = new RadialGradientBrush { Center = center, GradientOrigin = center, RadiusX = radius, RadiusY = radius };
        tint.GradientStops.Add(new GradientStop { Color = color });
        color.A = 0;
        tint.GradientStops.Add(new GradientStop { Color = color, Offset = 1 });
        tints.Children.Add(new Border { Background = tint });
    }

    private void ResetLight() => light.Center = light.GradientOrigin = new Point(.22, 0);

    public void Show(ScreenPoint point, double width, double height)
    {
        anchor = point;
        ResetLight();
        Position(width, height);
        window.AppWindow.Show();
        window.Activate();
        SetForegroundWindow(handle);
        if (!Animate) return;
        var visual = ElementCompositionPreview.GetElementVisual(root);
        var fade = visual.Compositor.CreateScalarKeyFrameAnimation();
        fade.InsertKeyFrame(0, 0);
        fade.InsertKeyFrame(1, 1);
        fade.Duration = TimeSpan.FromMilliseconds(200);
        visual.StartAnimation("Opacity", fade);
        var slide = visual.Compositor.CreateVector3KeyFrameAnimation();
        slide.InsertKeyFrame(0, new Vector3(0, 16, 0));
        slide.InsertKeyFrame(1, Vector3.Zero);
        slide.Duration = fade.Duration;
        slide.Target = "Translation";
        root.StartAnimation(slide);
    }

    public void ResizeWidth(double value) => Position(value, height);

    public void ResizeHeight(double value)
    {
        if (Visible && value > 0 && height != value) Position(width, value);
    }

    public void Hide()
    {
        if (!Visible) return;
        HiddenAt = Environment.TickCount64;
        window.AppWindow.Hide();
        Hidden?.Invoke();
    }

    private void Position(double requestedWidth, double requestedHeight)
    {
        width = requestedWidth;
        height = Math.Ceiling(requestedHeight);
        var display = DisplayArea.GetFromPoint(new PointInt32(anchor.X, anchor.Y), DisplayAreaFallback.Primary);
        var work = display.WorkArea;
        GetDpiForMonitor(Win32Interop.GetMonitorFromDisplayId(display.DisplayId), 0, out var dpi, out _);
        double scale = dpi / 96d;
        int gap = (int)Math.Ceiling(scale);
        int w = Math.Min((int)Math.Round(width * scale), work.Width - 2 * gap);
        int available = Math.Max(anchor.Y - work.Y, work.Y + work.Height - anchor.Y);
        int h = Math.Min((int)Math.Ceiling(height * scale), Math.Min(available, work.Height) - 2 * gap);
        int x = Math.Clamp(anchor.X - w / 2, work.X + gap, work.X + work.Width - w - gap);
        bool above = anchor.Y >= work.Y + work.Height / 2;
        int y = above ? anchor.Y - h - gap : anchor.Y + gap;
        y = Math.Clamp(y, work.Y + gap, work.Y + work.Height - h - gap);
        window.AppWindow.MoveAndResize(new RectInt32(x, y, w, h));
        int diameter = (int)Math.Round(56 * scale);
        var region = CreateRoundRectRgn(0, 0, w + 1, h + 1, diameter, diameter);
        if (SetWindowRgn(handle, region, true) == 0) DeleteObject(region);
    }

    public static Color ColorOf(string hex)
    {
        var rgb = Convert.ToInt32(hex[1..], 16);
        return Color.FromArgb(255, (byte)(rgb >> 16), (byte)(rgb >> 8), (byte)rgb);
    }

    private static bool IsDark(Color color)
    {
        static double Linear(byte channel)
        {
            var c = channel / 255d;
            return c <= .04045 ? c / 12.92 : Math.Pow((c + .055) / 1.055, 2.4);
        }
        return .2126 * Linear(color.R) + .7152 * Linear(color.G) + .0722 * Linear(color.B) < .196;
    }

    [DllImport("shcore.dll")]
    private static extern int GetDpiForMonitor(IntPtr monitor, int type, out uint x, out uint y);
    [DllImport("user32.dll")]
    private static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")]
    private static extern bool SetForegroundWindow(IntPtr handle);
    [DllImport("gdi32.dll")]
    private static extern IntPtr CreateRoundRectRgn(int left, int top, int right, int bottom, int width, int height);
    [DllImport("user32.dll")]
    private static extern int SetWindowRgn(IntPtr handle, IntPtr region, bool redraw);
    [DllImport("gdi32.dll")]
    private static extern bool DeleteObject(IntPtr handle);
}
