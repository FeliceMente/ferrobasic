Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q28 of docs/spec/level1.md: Try block that suspends at Sleep?
    ' Prints caught if the Try survives the pause and catches Mod by zero.
    ' The build can refuse the Try, or the resumed error can escape without
    ' the marker.
    ' Recording run 25 (B4J 10.70): the Try survives the pause: caught.
    ' FerroBASIC rejects this program.
    ' See docs/open-questions.md, Level 1.
    ResumeAndCatch
    StartMessageLoop
End Sub

Sub ResumeAndCatch
    Try
        Sleep(0)
        StopMessageLoop
        Dim Zero As Int
        Log(1 Mod Zero)
    Catch
        Log("caught")
        StopMessageLoop
    End Try
End Sub
