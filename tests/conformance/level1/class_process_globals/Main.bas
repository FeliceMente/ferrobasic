Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q9 of docs/spec/level1.md: Process_Globals in a class?
    ' If allowed and run, prints pg as well as appstart and initialize; if
    ' allowed and ignored, prints only appstart and initialize. The build
    ' can also refuse the extra Sub.
    ' Recording run 25 (B4J 10.70): builds, and the class's
    ' Process_Globals does not run: appstart, initialize.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Log("appstart")
    Dim p As Person
    p.Initialize
End Sub
