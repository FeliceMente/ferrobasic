Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' L1L12: do B4J's DateTime fields and Add follow JDK 19's
    ' GregorianCalendar, Julian before 15 October 1582?
    ' JDK 19 prints: pin=02/29/2024 year=02/28/2025 back=12/31/2022
    ' cutover=1582 10 4 277 5 next=10/15/1582 julian=02/29/1500
    ' october=10/30/1582 overflow=03/03/1582 (in a year numbered 1582,
    ' Calendar.add takes the month's length from a lenient copy, so a day
    ' past the month's end moves into the next month rather than pinned).
    ' FerroBASIC implements JDK 19's rules. See docs/open-questions.md, Level 1 library.
    Dim t As Long = 1706702400000 ' 2024-01-31T12:00:00Z
    Log("pin=" & DateTime.Date(DateTime.Add(t, 0, 1, 0)))
    Log("year=" & DateTime.Date(DateTime.Add(DateTime.Add(t, 0, 1, 0), 1, 0, 0)))
    Log("back=" & DateTime.Date(DateTime.Add(t, -1, 0, -31)))
    Dim before As Long = -12219292800001 ' the last millisecond of 4 October 1582
    Log("cutover=" & DateTime.GetYear(before) & " " & DateTime.GetMonth(before) & " " & DateTime.GetDayOfMonth(before) & " " & DateTime.GetDayOfYear(before) & " " & DateTime.GetDayOfWeek(before))
    Log("next=" & DateTime.Date(DateTime.Add(before, 0, 0, 1)))
    ' 1500 is a leap year in the Julian calendar.
    Log("julian=" & DateTime.Date(DateTime.DateParse("02/29/1500")))
    Log("october=" & DateTime.Date(DateTime.Add(DateTime.DateParse("09/30/1582"), 0, 1, 0)))
    Log("overflow=" & DateTime.Date(DateTime.Add(DateTime.DateParse("01/31/1582"), 0, 1, 0)))
End Sub
