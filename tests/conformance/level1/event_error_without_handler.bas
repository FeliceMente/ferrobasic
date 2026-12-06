Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q25 of docs/spec/level1.md: An unhandled event error without
    ' Application_Error?
    ' Prints next if the loop proceeds without the handler; an early exit
    ' leaves it out and the recorder reports the program ending.
    ' Recording run 25 (B4J 10.70): the program ends on an uncaught
    ' java.lang.RuntimeException wrapping the ArithmeticException, with
    ' no stdout (next never prints).
    ' FerroBASIC rejects this program.
    ' See docs/open-questions.md, Level 1.
    CallSubDelayed(Me, "Boom")
    CallSubDelayed(Me, "NextEvent")
    StartMessageLoop
End Sub

Sub Boom
    Dim Zero As Int
    Log(1 Mod Zero)
End Sub

Sub NextEvent
    Log("next")
    StopMessageLoop
End Sub
