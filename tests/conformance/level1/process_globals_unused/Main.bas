Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q1 of docs/spec/level1.md: Unused code module?
    ' Eager execution prints module2 globals before appstart; skipping the
    ' unused module prints only appstart.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Log("appstart")
End Sub
