Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q7 of docs/spec/level1.md: Local named like a module?
    ' Prints 7 if the local wins; output naming Module2 would show that the
    ' module wins, and a build refusal shows a collision.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Dim Module2 As Int = 7
    Log(Module2)
End Sub
