Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q5 of docs/spec/level1.md: Read another module's private variable?
    ' Prints 7 if B4J allows access; a build refusal shows the diagnostic.
    ' First refused by B4J 10.70 in recording run 25 (2026-12-06):
    ' "Unknown member: p"
    ' FerroBASIC refuses it too. See docs/open-questions.md.
    Log(Module2.P)
End Sub
