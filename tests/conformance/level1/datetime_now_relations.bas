Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' L1L9: Relations of DateTime.Now that hold on any machine at any time; no value
    ' derived from Now is printed (docs/compatibility-testing.md, "Machine-dependent
    ' values"). Expected: after=true (later than 2026-01-01T00:00:00Z), ordered=true
    ' (two consecutive readings do not decrease), quick=true (under an hour elapsed).
    ' A false line is the answer to look at. Now reads the wall clock: a clock step
    ' between two readings can also print false, so these lines are observations until
    ' the owner decides how they are imported (see docs/open-questions.md, L1L9).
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
