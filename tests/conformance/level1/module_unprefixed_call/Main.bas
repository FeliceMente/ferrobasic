Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q4 of docs/spec/level1.md: Unqualified call to another module?
    ' Prints module2 f if B4J finds the other module's Sub; otherwise the
    ' build gives the diagnostic.
    ' First refused by B4J 10.70 in recording run 25 (2026-12-06):
    ' "Undeclared variable 'f' is used before it was assigned any value."
    ' FerroBASIC refuses it too. See docs/open-questions.md.
    F
End Sub
