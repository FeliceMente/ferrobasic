Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' L1L9: Does the recorder's default time zone, UTC (-Duser.timezone=UTC, see
    ' docs/compatibility-testing.md, "Machine-dependent values"), reach DateTime?
    ' If it does: offset=0, july=0 (no DST in UTC), hour=0, then 01/01/1970 00:00:00
    ' from the default patterns. Another zone prints its offsets and local time instead.
    ' Recording run 25 (B4J 10.70): offset=0, july=0, hour=0, 01/01/1970
    ' 00:00:00.
    ' FerroBASIC refuses this program today. See docs/open-questions.md, Level 1 library.
    Log("offset=" & DateTime.TimeZoneOffset)
    ' 2026-07-01T00:00:00Z.
    Log("july=" & DateTime.GetTimeZoneOffsetAt(1782864000000))
    Log("hour=" & DateTime.GetHour(0))
    Log(DateTime.Date(0) & " " & DateTime.Time(0))
End Sub
