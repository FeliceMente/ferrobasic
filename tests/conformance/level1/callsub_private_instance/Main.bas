Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q31 of docs/spec/level1.md: Call a private Sub on an initialized
    ' instance?
    ' Prints private and false if CallSub reaches the Sub, true alone if it
    ' returns Null, or caught with a missing-Sub predicate. A build refusal
    ' gives the diagnostic.
    ' Recording run 25 (B4J 10.70): reaches the private Sub: private,
    ' false.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Dim p As Person
    p.Initialize
    Try
        Log(CallSub(p, "PrivateSub") = Null)
    Catch
        Log("caught")
        Log(LastException.Message.Contains("was not found"))
    End Try
End Sub
