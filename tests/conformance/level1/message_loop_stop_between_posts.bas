Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q24 of docs/spec/level1.md: StopMessageLoop between two posts?
    ' Prints A, after if the stop is queued between A and B; A, B, after if
    ' B also runs; or only after if the loop returns before A. B stops the
    ' loop if it runs.
    ' Recording run 25 (B4J 10.70): the stop is queued between the
    ' posts: A, after.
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
