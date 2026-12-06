Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q26 of docs/spec/level1.md: Second Wait For on a completed resumable
    ' Sub?
    ' Prints first: 3 if the first wait resumes, and true if the second wait
    ' raises an already-completed error. false means it raised a different
    ' error, second: means it delivered again, and finished alone after the
    ' first result means the second wait did not resume.
    ' Recording run 25 (B4J 10.70): first: 3, then true, finished: the
    ' second wait raises the already-completed error.
    ' FerroBASIC rejects this program.
    ' See docs/open-questions.md, Level 1.
    Observe
    CallSubDelayed(Me, "Finish")
    StartMessageLoop
End Sub

Sub Observe
    Dim R As ResumableSub = F
    Wait For (R) Complete (First As Int)
    Log("first: " & First)
    Try
        Wait For (R) Complete (Second As Int)
        Log("second: " & Second)
    Catch
        Log(LastException.Message.Contains("Resumable sub already completed"))
    End Try
End Sub

Sub F As ResumableSub
    If False Then Sleep(0)
    Return 3
End Sub

Sub Finish
    Log("finished")
    StopMessageLoop
End Sub
