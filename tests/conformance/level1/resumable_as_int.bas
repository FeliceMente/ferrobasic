Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q26 of docs/spec/level1.md: Resumable Sub declared As Int?
    ' If accepted, the call logs the value returned to AppStart and the
    ' resumed Sub stops the loop; a build refusal gives the diagnostic.
    ' First refused by B4J 10.70 in recording run 25 (2026-12-06):
    ' "Resumable subs return type must be ResumableSub (or none)."; FerroBASIC refuses it too.
    Log(F)
    StartMessageLoop
End Sub

Sub F As Int
    Sleep(0)
    StopMessageLoop
    Return 3
End Sub
