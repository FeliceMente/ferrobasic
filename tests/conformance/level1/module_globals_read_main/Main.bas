Sub Process_Globals
    Public X As Int = 5
End Sub

Sub AppStart (Args() As String)
    ' Q2 of docs/spec/level1.md: Module2 reads Main during startup?
    ' Prints 5 if Main has assigned its initializer, or 0 if Module2 sees
    ' only the default; B4J could also refuse the reference.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
End Sub
