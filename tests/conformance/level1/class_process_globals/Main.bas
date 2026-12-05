Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q9 of docs/spec/level1.md: Process_Globals in a class?
    ' If allowed and run, prints pg as well as appstart and initialize; if
    ' allowed and ignored, prints only appstart and initialize. The build
    ' can also refuse the extra Sub.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Log("appstart")
    Dim p As Person
    p.Initialize
End Sub
