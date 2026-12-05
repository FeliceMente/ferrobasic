Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q32 of docs/spec/level1.md: Error from CallSub nested in AppStart?
    ' Prints caught then after if AppStart catches it, only after if the
    ' call returns without propagating it, or neither if B4J exits early.
    ' FerroBASIC rejects this program.
    ' See docs/open-questions.md, Level 1.
    Try
        CallSub(Me, "Boom")
    Catch
        Log("caught")
    End Try
    Log("after")
End Sub

Sub Boom
    Dim Zero As Int
    Log(1 Mod Zero)
End Sub
