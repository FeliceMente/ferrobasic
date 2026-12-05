Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q21 of docs/spec/level1.md: #Event declaration without a handler?
    ' Prints initialized if the declaration builds without any receiver; a
    ' build refusal gives the diagnostic.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Dim p As Person
    p.Initialize
End Sub
