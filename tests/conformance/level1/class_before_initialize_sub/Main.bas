Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q12 of docs/spec/level1.md: Call a Sub before Initialize?
    ' Prints hello if the method runs or caught and a null-pointer predicate
    ' if it raises; a refusal gives the compile diagnostic.
    ' Recording run 25 (B4J 10.70): the Sub runs: hello.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Dim p As Person
    Try
        p.Hello
    Catch
        Log("caught")
        Log(LastException.Message.Contains("NullPointerException"))
    End Try
End Sub
