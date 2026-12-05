Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q11 of docs/spec/level1.md: Property with an uppercase Get prefix?
    ' Prints getter if B4J recognizes GetText as a property accessor;
    ' otherwise the build gives the diagnostic.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Dim p As Person
    p.Initialize
    Log(p.Text)
End Sub
