Sub Process_Globals
    Private p As Person
End Sub

Sub AppStart (Args() As String)
    ' Q18 of docs/spec/level1.md: Timer event initialized inside a class?
    ' Prints person tick if the event goes to the class instance or main
    ' tick if it goes to Main. Either handler disables the timer and stops
    ' the message loop.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    p.Initialize
    StartMessageLoop
End Sub

Sub Timer1_Tick
    Log("main tick")
    p.StopTicking
    StopMessageLoop
End Sub
