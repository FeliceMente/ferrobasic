Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q16 of docs/spec/level1.md: Compare Me with an alias of the instance?
    ' Prints true if Me compares equal to the instance, or false if it does
    ' not; a build refusal gives the diagnostic.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Dim p As Person
    p.Initialize
    p.Show(p)
End Sub
