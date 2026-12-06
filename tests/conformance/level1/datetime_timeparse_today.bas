Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' L1L9: Is TimeParse's date part today, in the default zone UTC? Only relations are
    ' printed (docs/compatibility-testing.md, "Machine-dependent values").
    ' Both parses are checked against the UTC day starts of the readings before and after
    ' them, which differ only if the calls span midnight. If each date part is the start
    ' of today: midnight=true (00:00:00 is a day start) and afternoon=true (12:34:56 is
    ' 45296000 ticks after one), then noon=true (the time of day alone is right). An
    ' epoch-only parser prints false for the first two; a day start in another zone too,
    ' with noon=false.
    ' Recording run 25 (B4J 10.70): midnight=true, afternoon=true,
    ' noon=true.
    ' FerroBASIC refuses this program today. See docs/open-questions.md, Level 1 library.
    Dim Before As Long = DateTime.Now
    Dim Midnight As Long = DateTime.TimeParse("00:00:00")
    Dim Later As Long = DateTime.TimeParse("12:34:56")
    Dim After As Long = DateTime.Now
    Dim FirstDay As Long = Before - Before Mod DateTime.TicksPerDay
    Dim LastDay As Long = After - After Mod DateTime.TicksPerDay
    Log("midnight=" & (Midnight = FirstDay Or Midnight = LastDay))
    Dim LaterDay As Long = Later - 45296000
    Log("afternoon=" & (LaterDay = FirstDay Or LaterDay = LastDay))
    Log("noon=" & (Later Mod DateTime.TicksPerDay = 45296000))
End Sub
