Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q40 of docs/spec/level1.md: Name a Sub through its own module?
    ' Prints main f if Main.F calls Main's own F; a build refusal gives the
    ' diagnostic.
    ' FerroBASIC refuses it until a recording settles it.
    ' See docs/open-questions.md, Level 1.
    Main.F
End Sub

Sub F
    Log("main f")
End Sub
