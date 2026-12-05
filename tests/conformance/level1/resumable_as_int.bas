Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q26 of docs/spec/level1.md: Resumable Sub declared As Int?
    ' If accepted, the call logs the value returned to AppStart and the
    ' resumed Sub stops the loop; a build refusal gives the diagnostic.
    ' FerroBASIC rejects this program.
    ' See docs/open-questions.md, Level 1.
    Log(F)
    StartMessageLoop
End Sub

Sub F As Int
    Sleep(0)
    StopMessageLoop
    Return 3
End Sub
