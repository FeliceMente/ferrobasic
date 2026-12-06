Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q30 of docs/spec/level1.md: Use a module name in CallSubDelayed?
    ' Prints module2 f then finish if the queued call dispatches, or only
    ' finish if it does nothing. B4J can also refuse the build or raise
    ' before dispatch.
    ' Recording run 25 (B4J 10.70): the queued call dispatches: module2
    ' f, finish.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    CallSubDelayed(Module2, "F")
    CallSubDelayed(Me, "Finish")
    StartMessageLoop
End Sub

Sub Finish
    Log("finish")
    StopMessageLoop
End Sub
