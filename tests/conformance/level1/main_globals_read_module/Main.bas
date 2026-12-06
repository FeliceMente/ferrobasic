Sub Process_Globals
    Log(Module2.X)
End Sub

Sub AppStart (Args() As String)
    ' Q2 of docs/spec/level1.md: Main reads Module2 during startup?
    ' Prints 5 if Module2 has assigned its initializer, or 0 if Main sees
    ' only the default; B4J could also refuse the reference.
    ' Recording run 25 (B4J 10.70): Main's Process_Globals, which runs
    ' first, sees Module2's variable at its default: 0.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
End Sub
