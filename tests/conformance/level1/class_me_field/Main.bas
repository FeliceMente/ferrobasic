Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q16 of docs/spec/level1.md: Read a class field through Me?
    ' Prints 7 if Me exposes the field; a build refusal gives the
    ' diagnostic.
    ' First refused by B4J 10.70 in recording run 25 (2026-12-06):
    ' "Unknown type: Object"
    ' FerroBASIC refuses it too. See docs/open-questions.md.
    Dim p As Person
    p.Initialize
    p.Show
End Sub
