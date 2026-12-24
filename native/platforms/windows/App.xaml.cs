using Microsoft.UI.Xaml;

namespace OpenCalendar;

public partial class App : Application
{
    private MainWindow? window;
    private Mutex? instance;

    public App() => InitializeComponent();

    protected override void OnLaunched(LaunchActivatedEventArgs args)
    {
        instance = new Mutex(true, @"Local\OpenCalendar.Native", out bool first);
        if (!first)
        {
            Exit();
            return;
        }
        window = new MainWindow();
    }
}
