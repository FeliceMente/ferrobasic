Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q11 of docs/spec/level1.md: Assign to a getter-only property?
    ' Prints assigned if B4J accepts the assignment, otherwise the compiler
    ' reports the refusal.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Dim p As Person
    p.Initialize
    p.Text = "a"
    Log("assigned")
End Sub
