Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q21 of docs/spec/level1.md: Callback without an #Event declaration?
    ' Prints done: 7 then after if CallSub2 reaches the receiver; only after
    ' if it returns without dispatch. A refusal or an early error would show
    ' a different outcome.
    ' Recording run 25 (B4J 10.70): CallSub2 reaches the receiver
    ' without #Event too: done: 7, after.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Dim p As Person
    p.Initialize(Me, "Test")
    p.Fire
    Log("after")
End Sub

Sub Test_Done (V As Int)
    Log("done: " & V)
End Sub
