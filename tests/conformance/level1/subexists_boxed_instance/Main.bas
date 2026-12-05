Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q35 of docs/spec/level1.md: SubExists with an Object holding an
    ' initialized instance?
    ' Prints true if F is found or false if it is absent. A raised error
    ' prints caught and predicates for class-cast and class-not-found
    ' errors. A build refusal gives the diagnostic.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Dim p As Person
    p.Initialize
    Dim o As Object = p
    Try
        Log(SubExists(o, "F"))
    Catch
        Log("caught")
        Log(LastException.Message.Contains("ClassCastException"))
        Log(LastException.Message.Contains("ClassNotFoundException"))
    End Try
End Sub

Sub F As Int
    Log("called")
    Return 7
End Sub
