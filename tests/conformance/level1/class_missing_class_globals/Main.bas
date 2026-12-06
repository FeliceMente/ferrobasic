Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q9 of docs/spec/level1.md: Class without Class_Globals?
    ' Prints initialize if B4J accepts the class and runs its initializer;
    ' otherwise records the refusal.
    ' First refused by B4J 10.70 in recording run 25 (2026-12-06):
    ' "Sub class_globals is missing."
    ' FerroBASIC refuses it too. See docs/open-questions.md.
    Dim p As Person
    p.Initialize
End Sub
