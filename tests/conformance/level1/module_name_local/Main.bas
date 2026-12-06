Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q7 of docs/spec/level1.md: Local named like a module?
    ' Prints 7 if the local wins; output naming Module2 would show that the
    ' module wins, and a build refusal shows a collision.
    ' First refused by B4J 10.70 in recording run 25 (2026-12-06):
    ' "Current declaration does not match previous one."
    ' FerroBASIC refuses it too. See docs/open-questions.md.
    Dim Module2 As Int = 7
    Log(Module2)
End Sub
