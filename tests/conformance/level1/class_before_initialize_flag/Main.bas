Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q12 of docs/spec/level1.md: IsInitialized before Initialize?
    ' Prints false if the instance has no initialized context, true if it
    ' already does, or a build diagnostic if the query is refused.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Dim p As Person
    Log(p.IsInitialized)
End Sub
