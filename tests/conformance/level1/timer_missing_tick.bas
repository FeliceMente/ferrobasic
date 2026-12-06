Sub Process_Globals
    Private Timer1 As Timer
    Private Watchdog As Timer
    Private Ticks As Int
End Sub

Sub AppStart (Args() As String)
    ' Q19 of docs/spec/level1.md: Timer without a Tick Sub?
    ' B4J may refuse the build or end at the first Timer1 tick with an
    ' error. If the loop survives to the watchdog, it prints end. The
    ' watchdog expects the timer's first post before its own second tick; a
    ' scheduler stall can hide the timer outcome.
    ' Recording run 25 (B4J 10.70): builds, and ends at the first tick
    ' on an uncaught java.lang.RuntimeException ("Sub timer1_tick was
    ' not found."), with no stdout.
    ' FerroBASIC rejects this program.
    ' See docs/open-questions.md, Level 1.
    Timer1.Initialize("Timer1", 10)
    Watchdog.Initialize("Watchdog", 250)
    Timer1.Enabled = True
    Watchdog.Enabled = True
    StartMessageLoop
    Log("end")
End Sub

Sub Watchdog_Tick
    Ticks = Ticks + 1
    If Ticks = 2 Then
        Timer1.Enabled = False
        Watchdog.Enabled = False
        StopMessageLoop
    End If
End Sub
