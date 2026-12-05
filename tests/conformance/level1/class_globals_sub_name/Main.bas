Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q10 of docs/spec/level1.md: Class_Globals Dim named like a Sub?
    ' Prints 7 if the field is read, 9 if the Sub is called, or a compile
    ' diagnostic if the name collides.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Dim p As Person
    p.Initialize
End Sub
