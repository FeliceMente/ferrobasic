Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q24 of docs/spec/level1.md: StopMessageLoop between two posts?
    ' Prints A, after if the stop is queued between A and B; A, B, after if
    ' B also runs; or only after if the loop returns before A. B stops the
    ' loop if it runs.
    ' FerroBASIC rejects this program.
    ' See docs/open-questions.md, Level 1.
    CallSubDelayed(Me, "A")
    StopMessageLoop
    CallSubDelayed(Me, "B")
    StartMessageLoop
    Log("after")
End Sub

Sub A
    Log("A")
End Sub

Sub B
    Log("B")
    StopMessageLoop
End Sub
