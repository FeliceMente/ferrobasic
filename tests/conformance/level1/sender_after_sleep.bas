Sub Process_Globals
    Private Timer1 As Timer
End Sub

Sub AppStart (Args() As String)
    ' Q23 of docs/spec/level1.md: Sender after Sleep in a Tick?
    ' Prints true if Sender is cleared or false if a value persists; a build
    ' refusal gives the diagnostic.
    ' FerroBASIC rejects this program.
    ' See docs/open-questions.md, Level 1.
    Timer1.Initialize("Timer1", 10)
    Timer1.Enabled = True
    StartMessageLoop
End Sub

Sub Timer1_Tick
    Timer1.Enabled = False
    Sleep(0)
    Log(Sender = Null)
    StopMessageLoop
End Sub
