using System.Runtime.InteropServices;
using System.Text.Json;

namespace OpenCalendar;

internal record CalendarDay(DateOnly Date, int Day, string Label, string Lunar,
    string Occasion, string Badge, bool InMonth, string[] Events);

internal record CalendarMonth(string Title, string[] Weekdays, CalendarDay[] Days, string Countdown);

internal static class CalendarCore
{
    private static readonly JsonSerializerOptions Json = new(JsonSerializerDefaults.Web);

    public static CalendarMonth Month(DateOnly today, DateOnly selected, bool mondayFirst,
        bool showHolidays, string ics)
    {
        var request = JsonSerializer.Serialize(new { today, selected, mondayFirst, showHolidays, ics });
        var result = oc_month(request);
        if (result == IntPtr.Zero) throw new InvalidOperationException("无法读取该月份的日历数据。");
        try
        {
            return JsonSerializer.Deserialize<CalendarMonth>(Marshal.PtrToStringUTF8(result)!, Json)!;
        }
        finally
        {
            oc_free(result);
        }
    }

    [DllImport("opencalendar_core", CallingConvention = CallingConvention.Cdecl, ExactSpelling = true)]
    private static extern IntPtr oc_month([MarshalAs(UnmanagedType.LPUTF8Str)] string request);

    [DllImport("opencalendar_core", CallingConvention = CallingConvention.Cdecl, ExactSpelling = true)]
    private static extern void oc_free(IntPtr result);
}
