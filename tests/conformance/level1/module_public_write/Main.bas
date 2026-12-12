Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q37 of docs/spec/level1.md: Assign another module's variable?
    ' Prints 9 if Main's assignment sets Module2's public X; a build
    ' refusal gives the diagnostic.
    ' FerroBASIC refuses it until a recording settles it.
    ' See docs/open-questions.md, Level 1.
    Module2.X = 9
    Module2.Show
End Sub
