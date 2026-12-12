Sub Process_Globals
    Type Module2 (X As Int)
End Sub

Sub AppStart (Args() As String)
    ' Q43 of docs/spec/level1.md: Type named like a module?
    ' Main declares a Type Module2. Prints the record if Dim p As Module2
    ' builds; a build refusal gives the diagnostic.
    ' FerroBASIC refuses it until a recording settles it.
    ' See docs/open-questions.md, Level 1.
    Dim p As Module2
    p.Initialize
    Log(p)
End Sub
