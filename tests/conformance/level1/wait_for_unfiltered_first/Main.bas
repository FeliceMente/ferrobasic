Sub Process_Globals
    Private x As Person
End Sub

Sub AppStart (Args() As String)
    ' Q34 of docs/spec/level1.md: Mixed Wait For filters with A registering
    ' first?
    ' A registration prints its registered label or its caught label and a
    ' null-pointer predicate. A resumed wait prints A: or B: with 1 from the
    ' class or 2 from Main, in delivery order.
    ' finished marks the end of dispatch.
    ' Recording run 25 (B4J 10.70): A registered, then B caught with the
    ' null-pointer predicate true, then A: 1, finished: B's filtered
    ' Wait For (x), registered after A's unfiltered one, raises a
    ' NullPointerException, and A gets the class's event.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    x.Initialize(Me)
    Try
        A
        Log("A registered")
    Catch
        Log("A caught")
        Log(LastException.Message.Contains("NullPointerException"))
    End Try
    Try
        B
        Log("B registered")
    Catch
        Log("B caught")
        Log(LastException.Message.Contains("NullPointerException"))
    End Try
    CallSubDelayed(x, "Fire")
    CallSubDelayed2(Me, "E", 2)
    CallSubDelayed(Me, "Finish")
    StartMessageLoop
End Sub

Sub A
    Wait For E (V As Int)
    Log("A: " & V)
End Sub

Sub B
    Wait For (x) E (V As Int)
    Log("B: " & V)
End Sub

Sub Finish
    Log("finished")
    StopMessageLoop
End Sub
