using System.Text.Json;
using Microsoft.Win32;

namespace OpenCalendar;

internal sealed record Preferences
{
    private static readonly string PathName = Path.Combine(CalendarCore.DataDir, "settings.json");
    public static readonly (string Name, string Value)[] Colors =
    [
        ("渐变玻璃（默认，跟随系统深浅色）", ""), ("纯白", "#ffffff"), ("雾蓝", "#e0efff"),
        ("薄荷绿", "#dcf5eb"), ("浅粉", "#fce6ed"), ("深灰蓝", "#202534")
    ];

    public int Palette { get; init; }
    public bool MondayFirst { get; init; }
    public bool Lunar { get; init; } = true;
    public bool Badges { get; init; } = true;
    public bool Holidays { get; init; } = true;
    public string CustomColor { get; init; } = "";
    public string TimeZone { get; init; } = "";
    public string ApiKey { get; init; } = "";
    public string[] RemovedAppleCalendarUrls { get; init; } = [];
    public bool AutoCheckUpdates { get; init; } = true;

    [System.Text.Json.Serialization.JsonIgnore]
    public string Background => CustomColor.Length != 0 ? CustomColor : Colors[Palette].Value;

    public static Preferences Load(out string error)
    {
        error = "";
        try
        {
            var data = JsonSerializer.Deserialize<Preferences>(File.ReadAllText(PathName));
            if (data == null || data.Palette < 0 || data.Palette >= Colors.Length ||
                data.RemovedAppleCalendarUrls == null || data.TimeZone == null || data.ApiKey == null ||
                data.CustomColor == null || data.CustomColor.Length != 0 &&
                !System.Text.RegularExpressions.Regex.IsMatch(data.CustomColor, "^#[0-9a-fA-F]{6}$"))
                throw new JsonException();
            return data;
        }
        catch (Exception ex) when (ex is FileNotFoundException or DirectoryNotFoundException)
        {
            return new();
        }
        catch (Exception ex) when (ex is JsonException or IOException or UnauthorizedAccessException)
        {
            error = "无法读取设置，请检查本地配置文件。";
            return new();
        }
    }

    public void Save()
    {
        Directory.CreateDirectory(CalendarCore.DataDir);
        File.WriteAllText(PathName + ".tmp", JsonSerializer.Serialize(this));
        File.Move(PathName + ".tmp", PathName, true);
    }
}

internal static class Autostart
{
    private const string Name = "OpenCalendar.Native";
    private const string Run = @"Software\Microsoft\Windows\CurrentVersion\Run";
    private const string Approved = @"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
    private static string Command => $"\"{Environment.ProcessPath}\" --autostart";

    public static bool IsEnabled()
    {
        using var run = Registry.CurrentUser.OpenSubKey(Run);
        if (run?.GetValue(Name) as string != Command) return false;
        using var approved = Registry.CurrentUser.OpenSubKey(Approved);
        return approved?.GetValue(Name) switch
        {
            null => true,
            byte[] { Length: >= 12 } data when data[0] is 2 or 6 => true,
            byte[] { Length: >= 12 } data when data[0] is 3 or 7 => false,
            _ => throw new InvalidDataException("无法识别系统启动项状态")
        };
    }

    public static void SetEnabled(bool enabled)
    {
        using var run = Registry.CurrentUser.CreateSubKey(Run);
        using var approved = Registry.CurrentUser.CreateSubKey(Approved);
        if (enabled)
        {
            run.SetValue(Name, Command);
            approved.SetValue(Name, new byte[12] { 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0 });
        }
        else
        {
            run.DeleteValue(Name, false);
            approved.DeleteValue(Name, false);
        }
    }
}
