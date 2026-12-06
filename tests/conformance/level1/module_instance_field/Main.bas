Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q17 of docs/spec/level1.md: Read a field of another module's instance?
    ' Prints 7 if the field is reached via Module2.P; a refusal identifies
    ' the unsupported access.
    ' Recording run 25 (B4J 10.70): Module2.P reaches the field: 7.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Module2.P.Initialize
    Log(Module2.P.N)
End Sub
