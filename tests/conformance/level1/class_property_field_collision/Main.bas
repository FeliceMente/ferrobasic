Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q11 of docs/spec/level1.md: Property named like a field?
    ' Prints field or getter if B4J resolves the name to the corresponding
    ' member; a build refusal shows the collision diagnostic.
    ' Recording run 25 (B4J 10.70): the field wins over the getter:
    ' field.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Dim p As Person
    p.Initialize
    Log(p.Text)
End Sub
