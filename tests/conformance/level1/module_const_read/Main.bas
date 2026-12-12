Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q38 of docs/spec/level1.md: Read another module's Const?
    ' Prints 3 if Main reads Module2's public Const; a build refusal gives
    ' the diagnostic.
    ' FerroBASIC refuses it until a recording settles it.
    ' See docs/open-questions.md, Level 1.
    Log(Module2.C)
End Sub
