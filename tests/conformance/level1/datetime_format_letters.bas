Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' L1L12: does B4J's DateTime format every SimpleDateFormat letter as
    ' JDK 19 does, in UTC and in a fixed zone SetTimeZone makes?
    ' JDK 19 prints, for 2023-11-14T22:13:20.123Z:
    ' utc=Tuesday Tue, 14 November Nov 11 2023 23 AD w46 W3 318 2 2 PM 10 10 22 UTC Coordinated Universal Time +0000 Z Z Z 123
    ' week=2025 2024 01 1
    ' zone=6 18 GMT-03:30 GMT-03:30 -0330 -03 -0330 -03:30
    ' big=+14 GMT+14:00 -12 GMT-12:00
    ' FerroBASIC implements JDK 19's rules. See docs/open-questions.md, Level 1 library.
    Dim t As Long = 1700000000123
    DateTime.DateFormat = "EEEE EEE, d MMMM MMM MM yyyy yy G 'w'w 'W'W D F u a h K k z zzzz Z X XX XXX S"
    Log("utc=" & DateTime.Date(t))
    ' 2024-12-30 is in week 1 of the week year 2025.
    DateTime.DateFormat = "YYYY yyyy ww w"
    Log("week=" & DateTime.Date(1735560000000))
    DateTime.SetTimeZone(-3.5)
    DateTime.DateFormat = "h H z zzzz Z X XX XXX"
    Log("zone=" & DateTime.Date(t))
    DateTime.DateFormat = "X z"
    DateTime.SetTimeZone(14)
    Dim east As String = DateTime.Date(t)
    DateTime.SetTimeZone(-12)
    Log("big=" & east & " " & DateTime.Date(t))
End Sub
