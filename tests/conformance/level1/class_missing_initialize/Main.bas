Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q9 of docs/spec/level1.md: Class without Initialize?
    ' Prints declared if B4J accepts declaring an instance of the class with
    ' no Initialize; otherwise records the refusal.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Dim p As Person
    Log("declared")
End Sub
