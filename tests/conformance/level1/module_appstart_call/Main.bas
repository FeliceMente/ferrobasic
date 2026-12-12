Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q44 of docs/spec/level1.md: Call Main's AppStart from another module?
    ' Module2.Again calls Main.AppStart once more. Prints appstart twice if
    ' it builds; a build refusal gives the diagnostic.
    ' FerroBASIC refuses it until a recording settles it.
    ' See docs/open-questions.md, Level 1.
    Log("appstart")
    If Args.Length = 0 Then Module2.Again
End Sub
