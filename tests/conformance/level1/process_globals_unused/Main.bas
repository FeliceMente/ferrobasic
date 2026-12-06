Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q1 of docs/spec/level1.md: Unused code module?
    ' Eager execution prints module2 globals before appstart; skipping the
    ' unused module prints only appstart.
    ' Recording run 25 (B4J 10.70): a code module starts before AppStart
    ' even when nothing uses it: module2 globals, appstart.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Log("appstart")
End Sub
