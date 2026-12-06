Sub Process_Globals
    Private Timer1 As Timer
End Sub

Sub AppStart (Args() As String)
    ' Q22 of docs/spec/level1.md: Sender in a Sub directly called from a
    ' Tick?
    ' Prints true if the helper sees Timer1 as Sender or false if it does
    ' not. A build refusal gives the diagnostic.
    ' Recording run 25 (B4J 10.70): a Sub called directly from the Tick
    ' sees Timer1: true.
    ' FerroBASIC rejects this program.
    ' See docs/open-questions.md, Level 1.
    Timer1.Initialize("Timer1", 10)
    Timer1.Enabled = True
    StartMessageLoop
End Sub

Sub Timer1_Tick
    Timer1.Enabled = False
    ShowSender
    StopMessageLoop
End Sub

Sub ShowSender
    Log(Sender = Timer1)
End Sub
