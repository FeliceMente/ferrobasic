Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' L1L12: which patterns do DeviceDefaultDateFormat and
    ' DeviceDefaultTimeFormat give in en-US on the recording machine's JVM?
    ' JDK 19 (CLDR 41): MMM d, y and h:mm:ss a, with an ordinary space
    ' (32) before the a; JDK 20 and later put a narrow no-break space (8239)
    ' there. JDK 19 prints date=MMM d, y, time=h:mm:ss a and codes=58 58 32
    ' (the codes of the time pattern's separators); JDK 20 prints
    ' time=h:mm:ss~a and codes=58 58 8239.
    ' FerroBASIC gives JDK 19's. See docs/open-questions.md, Level 1 library.
    Log("date=" & DateTime.DeviceDefaultDateFormat)
    Dim t As String = DateTime.DeviceDefaultTimeFormat
    Dim codes As StringBuilder
    codes.Initialize
    For i = 0 To t.Length - 1
        Dim c As Char = t.CharAt(i)
        If Not(Regex.IsMatch("[a-zA-Z]", c)) Then codes.Append(Asc(c)).Append(" ")
    Next
    Log("time=" & t.Replace(Chr(8239), "~"))
    Log("codes=" & codes.ToString.Trim)
End Sub
