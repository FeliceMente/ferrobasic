Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q32 of docs/spec/level1.md: Error from CallSub nested in a delayed
    ' event?
    ' Prints caught then after if the delayed Sub catches the nested error,
    ' only after if the call returns without propagating it, or neither if
    ' B4J exits early.
    ' Recording run 25 (B4J 10.70): the delayed Sub catches it: caught,
    ' after.
    ' FerroBASIC rejects this program.
    ' See docs/open-questions.md, Level 1.
    CallSubDelayed(Me, "Outer")
    StartMessageLoop
End Sub

Sub Outer
    Try
        CallSub(Me, "Boom")
    Catch
        Log("caught")
    End Try
    Log("after")
    StopMessageLoop
End Sub

Sub Boom
    Dim Zero As Int
    Log(1 Mod Zero)
End Sub
