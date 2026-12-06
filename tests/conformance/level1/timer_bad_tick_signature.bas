Sub Process_Globals
    Private Timer1 As Timer
    Private Watchdog As Timer
    Private Ticks As Int
End Sub

Sub AppStart (Args() As String)
    ' Q20 of docs/spec/level1.md: Timer Tick Sub with an extra argument?
    ' B4J may refuse the build or end at the first Timer1 tick with an
    ' error. If the loop survives to the watchdog, it prints end. If B4J
    ' calls the handler, it also prints tick: with the supplied argument.
    ' The watchdog expects the timer's first post before its own second
    ' tick; a scheduler stall can hide the timer outcome.
    ' Recording run 25 (B4J 10.70): builds, and ends at the first tick
    ' on an uncaught java.lang.RuntimeException ("Sub timer1_tick
    ' signature does not match expected signature."), with no stdout.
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

Sub Timer1_Tick (X As Int)
    Log("tick: " & X)
End Sub
