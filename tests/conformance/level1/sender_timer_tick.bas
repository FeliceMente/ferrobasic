Sub Process_Globals
    Private Timer1 As Timer
End Sub

Sub AppStart (Args() As String)
    ' Q22 of docs/spec/level1.md: Sender in a Timer Tick?
    ' Prints true if Sender is Timer1 or false if it is another value. A
    ' build refusal gives the diagnostic.
    ' Recording run 25 (B4J 10.70): Sender is Timer1: true.
    ' FerroBASIC rejects this program.
    ' See docs/open-questions.md, Level 1.
    Timer1.Initialize("Timer1", 10)
    Timer1.Enabled = True
    StartMessageLoop
End Sub

Sub Timer1_Tick
    Timer1.Enabled = False
    Log(Sender = Timer1)
    StopMessageLoop
End Sub
