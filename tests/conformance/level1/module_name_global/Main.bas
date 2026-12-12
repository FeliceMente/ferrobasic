Sub Process_Globals
    Dim Module2 As Int = 4
End Sub

Sub AppStart (Args() As String)
    ' Q43 of docs/spec/level1.md: Module variable named like a module?
    ' Main declares Module2 in Process_Globals. Prints 4 if the variable
    ' wins, null if the module does; a build refusal gives the diagnostic.
    ' FerroBASIC refuses it until a recording settles it.
    ' See docs/open-questions.md, Level 1.
    Log(Module2)
End Sub
