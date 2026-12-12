Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q39 of docs/spec/level1.md: Read another module's loop variable?
    ' Module2's Process_Globals declares I by its loop alone. Prints 3 if
    ' Main reads it as a public variable; a build refusal gives the
    ' diagnostic.
    ' FerroBASIC refuses it until a recording settles it.
    ' See docs/open-questions.md, Level 1.
    Log(Module2.I)
End Sub
