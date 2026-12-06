Sub Process_Globals
    Private Result As ResumableSub
End Sub

Sub AppStart (Args() As String)
    ' Q26 of docs/spec/level1.md: Completed before and after the completion
    ' post?
    ' Prints two booleans. false, true means Completed changed when the loop
    ' processed the return; true, true means it was already set when F
    ' returned to AppStart.
    ' Recording run 25 (B4J 10.70): Completed changes when the loop
    ' processes the return: false, true.
    ' FerroBASIC rejects this program.
    ' See docs/open-questions.md, Level 1.
    Result = F
    Log(Result.Completed)
    CallSubDelayed(Me, "Observe")
    StartMessageLoop
End Sub

Sub F As ResumableSub
    If False Then Sleep(0)
    Return 3
End Sub

Sub Observe
    Log(Result.Completed)
    StopMessageLoop
End Sub
