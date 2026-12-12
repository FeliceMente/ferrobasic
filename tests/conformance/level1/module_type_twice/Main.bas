Sub Process_Globals
    Type Pt (X As Int)
End Sub

Sub AppStart (Args() As String)
    ' Q42 of docs/spec/level1.md: Two modules declare a Type of one name?
    ' Main and Module2 each declare Pt. Prints Main's class,
    ' b4j.example.main$_pt, if Main's own Type wins in Main, or
    ' b4j.example.module2$_pt; a build refusal gives the diagnostic.
    ' FerroBASIC refuses it until a recording settles it.
    ' See docs/open-questions.md, Level 1.
    Dim p As Pt
    p.Initialize
    Log(GetType(p))
End Sub
