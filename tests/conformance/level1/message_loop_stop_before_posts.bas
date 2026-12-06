Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q24 of docs/spec/level1.md: StopMessageLoop before any post?
    ' Prints after alone if the stop is queued first; fallback then after if
    ' the early stop is ineffective and the fallback must stop the loop.
    ' Recording run 25 (B4J 10.70): the stop is queued first: after.
    ' FerroBASIC rejects this program.
    ' See docs/open-questions.md, Level 1.
    StopMessageLoop
    CallSubDelayed(Me, "Fallback")
    StartMessageLoop
    Log("after")
End Sub

Sub Fallback
    Log("fallback")
    StopMessageLoop
End Sub
