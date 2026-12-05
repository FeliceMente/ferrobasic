Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q4 of docs/spec/level1.md: Unqualified call to another module?
    ' Prints module2 f if B4J finds the other module's Sub; otherwise the
    ' build gives the diagnostic.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    F
End Sub
