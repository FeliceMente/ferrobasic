Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q5 of docs/spec/level1.md: Call another module's private Sub?
    ' Prints private sub if B4J allows the call; a build refusal shows the
    ' diagnostic.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Module2.G
End Sub
