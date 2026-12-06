Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q11 of docs/spec/level1.md: Assign to a getter-only property?
    ' Prints assigned if B4J accepts the assignment, otherwise the compiler
    ' reports the refusal.
    ' First refused by B4J 10.70 in recording run 25 (2026-12-06):
    ' "Property: _text is readonly."
    ' FerroBASIC refuses it too. See docs/open-questions.md.
    Dim p As Person
    p.Initialize
    p.Text = "a"
    Log("assigned")
End Sub
