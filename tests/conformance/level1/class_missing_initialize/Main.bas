Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q9 of docs/spec/level1.md: Class without Initialize?
    ' A successful declaration prints declared. A readable default Int
    ' field prints 0; a failed read prints caught and a null-pointer
    ' predicate. B4J may refuse the class or the field access at build time.
    ' Recording run 25 (B4J 10.70): builds, and the field reads its
    ' default: declared, 0.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Dim p As Person
    Log("declared")
    Try
        Log(p.N)
    Catch
        Log("caught")
        Log(LastException.Message.Contains("NullPointerException"))
    End Try
End Sub
