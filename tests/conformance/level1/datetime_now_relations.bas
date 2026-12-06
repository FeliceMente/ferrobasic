Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' L1L9: Relations of DateTime.Now that hold on any machine at any time; no value
    ' derived from Now is printed (docs/compatibility-testing.md, "Machine-dependent
    ' values"). Expected: after=true (later than 2026-01-01T00:00:00Z), ordered=true
    ' (two consecutive readings do not decrease), quick=true (under an hour elapsed).
    ' A false line is the answer to look at. Now reads the wall clock, so a clock step
    ' during the run (backward between two readings, or forward by over an hour) can
    ' also print false; a re-run settles it (docs/compatibility-testing.md).
    ' Recording run 25 (B4J 10.70): after=true, ordered=true,
    ' quick=true, total=5000050000.
    ' FerroBASIC refuses this program today. See docs/open-questions.md, Level 1 library.
    Dim First As Long = DateTime.Now
    Dim Second As Long = DateTime.Now
    Log("after=" & (First > 1767225600000))
    Log("ordered=" & (Second >= First))
    Dim Total As Long = 0
    For i = 1 To 100000
        Total = Total + i
    Next
    Dim Last As Long = DateTime.Now
    Log("quick=" & (Last - First < DateTime.TicksPerHour))
    Log("total=" & Total)
End Sub
