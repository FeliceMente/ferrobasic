Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q47 of docs/spec/level1.md: A module's name alone as a statement?
    ' Main has a Sub named Module2. Prints sub if the statement calls it,
    ' nothing if it does nothing; a build refusal gives the diagnostic.
    ' FerroBASIC refuses it until a recording settles it.
    ' See docs/open-questions.md, Level 1.
    Module2
    Log("after")
End Sub

Sub Module2
    Log("sub")
End Sub
