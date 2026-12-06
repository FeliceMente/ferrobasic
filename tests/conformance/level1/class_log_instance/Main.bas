Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q15 of docs/spec/level1.md: Log an instance?
    ' The before and after labels identify the two initialization states.
    ' The output shows which field names and values are printed, their case
    ' and order, and any line breaks. A raised error prints caught and a
    ' null-pointer predicate.
    ' Recording run 25 (B4J 10.70): before Initialize, [zebra=0, apple=,
    ' middle=false, a line break, , hidden=0, main=null]; after it the
    ' same with 7, x, true and 9. Fields print lower-cased, in
    ' declaration order, private ones included, followed by main.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Log("before")
    Dim p As Person
    Show(p)
    p.Initialize
    Log("after")
    Show(p)
End Sub

Sub Show (p As Person)
    Try
        Log(p)
    Catch
        Log("caught")
        Log(LastException.Message.Contains("NullPointerException"))
    End Try
End Sub
