Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q13 of docs/spec/level1.md: Initialize the same instance twice?
    ' Prints 1 if Class_Globals runs again or 5 if the existing value is
    ' retained; caught distinguishes a rejected second call at run time.
    ' Recording run 25 (B4J 10.70): Class_Globals runs again: 1.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Dim p As Person
    p.Initialize
    p.N = 5
    Try
        p.Initialize
        Log(p.N)
    Catch
        Log("caught")
    End Try
End Sub
