Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q5 of docs/spec/level1.md: Read another module's Dim variable?
    ' Prints 8 if Module2's Dim declares a public variable; otherwise the
    ' build gives the access diagnostic.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Log(Module2.D)
End Sub
