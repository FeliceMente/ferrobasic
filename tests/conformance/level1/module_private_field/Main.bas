Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q5 of docs/spec/level1.md: Read another module's private variable?
    ' Prints 7 if B4J allows access; a build refusal shows the diagnostic.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Log(Module2.P)
End Sub
