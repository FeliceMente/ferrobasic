Sub Process_Globals
    Private Timer1 As Timer
End Sub

Sub AppStart (Args() As String)
    ' Q22 of docs/spec/level1.md: Sender after a nested CallSub?
    ' Prints nested if G runs and true if Sender was cleared or false if it
    ' still has a value. A build refusal gives the diagnostic.
    ' Recording run 25 (B4J 10.70): nested, then true: Sender is Null
    ' after the nested CallSub.
    ' FerroBASIC rejects this program.
    ' See docs/open-questions.md, Level 1.
    Timer1.Initialize("Timer1", 10)
    Timer1.Enabled = True
    StartMessageLoop
End Sub

Sub Timer1_Tick
    Timer1.Enabled = False
    CallSub(Me, "G")
    Log(Sender = Null)
    StopMessageLoop
End Sub

Sub G
    Log("nested")
End Sub
