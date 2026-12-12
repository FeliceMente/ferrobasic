Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' L1L12: does B4J's DateParse follow JDK 19's strict SimpleDateFormat?
    ' JDK 19 accepts a date that exists, a prefix of the text, blanks before
    ' a number, fewer digits than the pattern and, between two numbers,
    ' exactly the pattern's width; it refuses 30 February and month 13.
    ' It prints: leap=1709164800000 prefix=1580688000000 blank=1577923200000
    ' short=1578182400000 joined=1578182400000 feb30=error month13=error
    ' two=2005 week=1577577600000
    ' FerroBASIC implements JDK 19's rules. See docs/open-questions.md, Level 1 library.
    Try1("leap", "MM/dd/yyyy", "02/29/2024")
    Try1("prefix", "MM/dd/yyyy", "2/3/2020xyz")
    Try1("blank", "MM/dd/yyyy", " 01/02/2020")
    Try1("short", "yyyy-MM-dd", "2020-1-5")
    Try1("joined", "yyyyMMdd", "20200105")
    Try1("feb30", "MM/dd/yyyy", "02/30/2023")
    Try1("month13", "MM/dd/yyyy", "13/01/2020")
    ' A two-digit year falls in the 100 years from 80 years ago.
    DateTime.DateFormat = "yy"
    Log("two=" & DateTime.GetYear(DateTime.DateParse("05")))
    ' Week 1 of 2020 starts on Sunday 29 December 2019.
    Try1("week", "YYYY ww EEE", "2020 01 Sun")
End Sub

Sub Try1 (Label As String, Pattern As String, Text As String)
    DateTime.DateFormat = Pattern
    Try
        Log(Label & "=" & DateTime.DateParse(Text))
    Catch
        Log(Label & "=error")
    End Try
End Sub
