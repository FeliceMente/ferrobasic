Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q6 of docs/spec/level1.md: Same Sub name in Main and Module2?
    ' Prints main f, then module2 f if the names resolve in separate
    ' modules; a build refusal or two copies of one label shows a different
    ' result.
    ' Recording run 25 (B4J 10.70): each module has its own F: main f,
    ' module2 f.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    F
    Module2.F
End Sub

Sub F
    Log("main f")
End Sub
