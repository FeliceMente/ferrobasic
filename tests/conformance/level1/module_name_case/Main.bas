Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q6 of docs/spec/level1.md: Case of the module and Sub name?
    ' Prints module2 f if module2.f resolves to Module2.F; a build refusal
    ' shows which name fails.
    ' Recording run 25 (B4J 10.70): module2.f reaches Module2.F: module2
    ' f.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    module2.f
End Sub
