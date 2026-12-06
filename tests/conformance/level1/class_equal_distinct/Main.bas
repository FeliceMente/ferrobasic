Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q16 of docs/spec/level1.md: Equality of distinct instances?
    ' Prints false for identity or true if separately initialized empty
    ' instances compare equal; a build refusal gives the diagnostic.
    ' Recording run 25 (B4J 10.70): false: = compares identity.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Dim p As Person
    p.Initialize
    Dim q As Person
    q.Initialize
    Log(p = q)
End Sub
