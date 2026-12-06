Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q12 of docs/spec/level1.md: Read a field before Initialize?
    ' Prints x for the declared value, null for a null value, a blank line
    ' for an empty string, or a caught-error label and a null-pointer
    ' predicate. A refusal gives the compile diagnostic.
    ' Recording run 25 (B4J 10.70): a String field reads empty, not its
    ' declared value: a blank line.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Dim p As Person
    Try
        Log(p.Name)
    Catch
        Log("caught")
        Log(LastException.Message.Contains("NullPointerException"))
    End Try
End Sub
