Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' L1L9: Is TimeParse's date part today, in the default zone UTC? Only relations are
    ' printed (docs/compatibility-testing.md, "Machine-dependent values").
    ' If the date part is the start of today: midnight=true (a multiple of TicksPerDay),
    ' within=true (between the start of the day before the first reading and the second
    ' reading), noon=true (12:34:56 is 45296000 ticks into its day). An epoch-only parser
    ' prints within=false; a day start in another zone prints midnight=false.
    ' FerroBASIC refuses this program today. See docs/open-questions.md, Level 1 library.
    Dim Before As Long = DateTime.Now
    Dim Midnight As Long = DateTime.TimeParse("00:00:00")
    Dim Later As Long = DateTime.TimeParse("12:34:56")
    Dim After As Long = DateTime.Now
    Log("midnight=" & (Midnight Mod DateTime.TicksPerDay = 0))
    Log("within=" & (Midnight > Before - DateTime.TicksPerDay And Midnight <= After))
    Log("noon=" & (Later Mod DateTime.TicksPerDay = 45296000))
End Sub
