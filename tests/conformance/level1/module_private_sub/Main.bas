Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q5 of docs/spec/level1.md: Call another module's private Sub?
    ' Prints private sub if B4J allows the call; a build refusal shows the
    ' diagnostic.
    ' First refused by B4J 10.70 in recording run 25 (2026-12-06):
    ' "Unknown member: g"
    ' FerroBASIC refuses it too. See docs/open-questions.md.
    Module2.G
End Sub
