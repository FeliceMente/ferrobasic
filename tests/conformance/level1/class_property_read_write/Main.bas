Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q11 of docs/spec/level1.md: Read and write a property?
    ' Prints a if the assignment calls setText and the read calls getText; a
    ' refusal or a different value would show that the syntax does not use
    ' both accessors.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Dim p As Person
    p.Initialize
    p.Text = "a"
    Log(p.Text)
End Sub
