Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q27 of docs/spec/level1.md: Error after a pause with Try around
    ' StartMessageLoop?
    ' Prints caught then after if AppStart catches the resumed error; only
    ' after if the loop swallows it and honors the queued stop. An early
    ' process exit leaves both markers out.
    ' Recording run 25 (B4J 10.70): AppStart catches the resumed error:
    ' caught, after.
    ' FerroBASIC rejects this program.
    ' See docs/open-questions.md, Level 1.
    ResumeAndFail
    Try
        StartMessageLoop
    Catch
        Log("caught")
    End Try
    Log("after")
End Sub

Sub ResumeAndFail
    Sleep(0)
    StopMessageLoop
    Dim Zero As Int
    Log(1 Mod Zero)
End Sub
