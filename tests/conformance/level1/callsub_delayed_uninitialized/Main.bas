Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q33 of docs/spec/level1.md: CallSubDelayed on an uninitialized
    ' instance?
    ' Prints caught and true for a null-pointer error, caught and false for
    ' another error, or posted if it returns normally.
    ' Recording run 25 (B4J 10.70): a null-pointer error: caught, true.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Dim p As Person
    Try
        CallSubDelayed(p, "Hello")
        Log("posted")
    Catch
        Log("caught")
        Log(LastException.Message.Contains("NullPointerException"))
    End Try
End Sub
