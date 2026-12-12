Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q46 of docs/spec/level1.md: Loop variable named like a module?
    ' Prints 1 and 2 if the For declares a local Module2; a build refusal
    ' gives the diagnostic (a Dim of one is refused: module_name_local).
    ' FerroBASIC refuses it until a recording settles it.
    ' See docs/open-questions.md, Level 1.
    For Module2 = 1 To 2
        Log(Module2)
    Next
End Sub
