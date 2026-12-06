Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q11 of docs/spec/level1.md: Property with an uppercase Get prefix?
    ' Prints getter if B4J recognizes GetText as a property accessor;
    ' otherwise the build gives the diagnostic.
    ' First refused by B4J 10.70 in recording run 25 (2026-12-06):
    ' "Unknown member: text"
    ' FerroBASIC refuses it too. See docs/open-questions.md.
    Dim p As Person
    p.Initialize
    Log(p.Text)
End Sub
