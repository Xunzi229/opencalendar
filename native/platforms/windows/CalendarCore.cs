using System.Globalization;
using System.Runtime.InteropServices;
using System.Text.Json;
using System.Text.Json.Nodes;

namespace OpenCalendar;

internal record CalendarDay(DateOnly Date, int Day, string Label, string Lunar, string Occasion,
    string Badge, bool InMonth, string Weekday, string[] Dots, EventGroup[] Groups, string EventDescription);
internal record EventGroup(string Name, string Color, string Events);
internal record Holiday(string Label, string StartDate, string Status);
internal record MonthEvent(string Name, string Color, string Title, string Range, DateOnly JumpDate);
internal record CalendarMonth(string[] Weekdays, CalendarDay[] Days, CalendarDay Selected,
    string Countdown, bool MissingSchedule, Holiday[] Holidays, MonthEvent[] MonthEvents,
    bool HasSubscriptions, bool HasEnabledSubscriptions, bool SubscriptionError, string IcsError);
internal record Almanac(DateOnly Date, string LunarMonthLabel, string LunarDayLabel,
    string GanzhiYear, string Zodiac, string Good, string Bad);
internal record Subscription(string Url, string Name, string Color, bool Enabled, long UpdatedAt, string Error);
internal record Preset(string Url, string Name, string Color);
internal record CalendarColor(string Name, string Value);
internal record Update(string Date, string Latest, bool Available, bool Failed, string ReleaseUrl, string DownloadUrl);
internal record ServiceState(string Version, Subscription[] Subscriptions, Preset[] Presets, CalendarColor[] Colors, Update Update, string SubscriptionError);
internal record Clock(DateOnly Date, string Weekday, string Offset, string Tooltip);
internal record Zone([property: System.Text.Json.Serialization.JsonPropertyName("zone")] string ZoneId, string Label, string Offset)
{
    public override string ToString() => $"{Label}    {Offset}";
}

internal static class CalendarCore
{
    private record Response<T>(T Data, string? Error);
    private static readonly JsonSerializerOptions Json = new(JsonSerializerDefaults.Web);
    public static readonly string DataDir = Path.Combine(
        Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "OpenCalendar.Native");

    public static CalendarMonth Month(DateOnly today, DateOnly selected, DateOnly view, Preferences settings,
        string ics = "", string icsName = "", bool preview = false)
    {
        var request = JsonSerializer.Serialize(new
        {
            today, selected, viewMonth = view.ToString("yyyy-MM", CultureInfo.InvariantCulture),
            mondayFirst = settings.MondayFirst, showHolidays = settings.Holidays,
            dataDir = preview ? "" : DataDir, ics, icsName
        });
        return JsonSerializer.Deserialize<CalendarMonth>(Read(oc_month(request)), Json)!;
    }

    public static Clock Now(string timeZone) => Service<Clock>(new { action = "clock", timeZone, format = "", clockFormat = "", style = "original" });
    public static Zone[] Zones(string query = "") => Service<Zone[]>(new { action = "zones", query });
    public static ServiceState State(DateOnly today) => Service<ServiceState>(new { action = "state", dataDir = DataDir, today });
    public static Almanac? CachedAlmanac(DateOnly today, string apiKey) =>
        Service<Almanac?>(new { action = "almanac", dataDir = DataDir, date = today, today, apiKey, cachedOnly = true });

    public static Task<T> Run<T>(DateOnly today, string action, object parameters) => Task.Run(() =>
    {
        var request = JsonSerializer.SerializeToNode(parameters, Json)!.AsObject();
        request["action"] = action;
        request["today"] = JsonValue.Create(today);
        request["dataDir"] = DataDir;
        return Service<T>(request);
    });

    private static T Service<T>(object request)
    {
        var response = JsonSerializer.Deserialize<Response<T>>(Read(oc_service(JsonSerializer.Serialize(request, Json))), Json)!;
        if (response.Error != null) throw new InvalidOperationException(response.Error);
        return response.Data;
    }

    private static string Read(IntPtr result)
    {
        if (result == IntPtr.Zero) throw new InvalidOperationException("无法读取日历数据。");
        try { return Marshal.PtrToStringUTF8(result)!; }
        finally { oc_free(result); }
    }

    [DllImport("opencalendar_core", CallingConvention = CallingConvention.Cdecl, ExactSpelling = true)]
    private static extern IntPtr oc_month([MarshalAs(UnmanagedType.LPUTF8Str)] string request);

    [DllImport("opencalendar_core", CallingConvention = CallingConvention.Cdecl, ExactSpelling = true)]
    private static extern IntPtr oc_service([MarshalAs(UnmanagedType.LPUTF8Str)] string request);

    [DllImport("opencalendar_core", CallingConvention = CallingConvention.Cdecl, ExactSpelling = true)]
    private static extern void oc_free(IntPtr result);
}
