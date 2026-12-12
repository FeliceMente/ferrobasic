Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q47 of docs/spec/level1.md: A module's name with arguments?
    ' Main has a Sub Module2 (n As Int). Prints 6 if Module2(3) calls it; a
    ' build refusal gives the diagnostic.
    ' FerroBASIC refuses it until a recording settles it.
    ' See docs/open-questions.md, Level 1.
    Log(Module2(3))
End Sub

Sub Module2 (n As Int) As Int
    Return n * 2
End Sub
