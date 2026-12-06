Sub Process_Globals
    Private p As Person
    Private Watchdog As Timer
End Sub

Sub AppStart (Args() As String)
    ' Q18 of docs/spec/level1.md: Timer event initialized inside a class?
    ' Prints person tick if the event goes to the class instance or main
    ' tick if it goes to Main. Either handler disables the timer and stops
    ' the message loop. The watchdog prints no tick and stops the loop
    ' if neither handler runs before its longer interval expires. A
    ' scheduler stall can hide a late tick.
    ' Recording run 25 (B4J 10.70): the event goes to the instance:
    ' person tick.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Watchdog.Initialize("Watchdog", 1000)
    p.Initialize
    Watchdog.Enabled = True
    StartMessageLoop
End Sub

Sub Timer1_Tick
    Log("main tick")
    Watchdog.Enabled = False
    p.StopTicking
    StopMessageLoop
End Sub

Sub Watchdog_Tick
    Watchdog.Enabled = False
    p.StopTicking
    Log("no tick")
    StopMessageLoop
End Sub
