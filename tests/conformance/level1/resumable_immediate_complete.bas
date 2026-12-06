Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q26 of docs/spec/level1.md: Wait For a resumable Sub that returns
    ' before pausing?
    ' Prints 3 if the first waiter receives the queued completion. The FIFO
    ' fallback prints no completion if the wait has not resumed. A build
    ' refusal or early error gives a different outcome.
    ' Recording run 25 (B4J 10.70): the waiter receives the queued
    ' completion: 3.
    ' FerroBASIC rejects this program.
    ' See docs/open-questions.md, Level 1.
    Observe
    CallSubDelayed(Me, "Finish")
    StartMessageLoop
End Sub

Sub Observe
    Wait For (F) Complete (R As Int)
    Log(R)
    ExitApplication
End Sub

Sub F As ResumableSub
    If False Then Sleep(0)
    Return 3
End Sub

Sub Finish
    Log("no completion")
    StopMessageLoop
End Sub
