Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q10 of docs/spec/level1.md: Class_Globals Dim named like a Sub?
    ' Prints 7 if the field is read, 9 if the Sub is called, or a compile
    ' diagnostic if the name collides.
    ' First refused by B4J 10.70 in recording run 25 (2026-12-06):
    ' "Variable name cannot be the same as a sub name (value)."
    ' FerroBASIC refuses it too. See docs/open-questions.md.
    Dim p As Person
    p.Initialize
End Sub
