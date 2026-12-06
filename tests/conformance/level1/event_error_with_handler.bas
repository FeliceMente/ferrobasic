Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q25 of docs/spec/level1.md: An unhandled event error with
    ' Application_Error?
    ' Prints handled then next if the handler runs and suppresses the error.
    ' Prints next if the loop proceeds without the handler; an early exit
    ' leaves it out and the recorder reports the program ending.
    ' Recording run 25 (B4J 10.70): the handler runs and the loop goes
    ' on: handled, next.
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

Sub Application_Error (Error As Exception, StackTrace As String) As Boolean
    Log("handled")
    Return False
End Sub
