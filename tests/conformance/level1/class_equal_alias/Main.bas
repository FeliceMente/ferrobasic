Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q16 of docs/spec/level1.md: Equality of two aliases?
    ' Prints true if aliases compare equal, false if they do not; a build
    ' refusal gives the diagnostic.
    ' Recording run 25 (B4J 10.70): true.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Dim p As Person
    p.Initialize
    Dim p2 As Person = p
    Log(p2 = p)
End Sub
