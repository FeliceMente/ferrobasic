Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q31 of docs/spec/level1.md: Call a missing Sub on an uninitialized
    ' instance?
    ' Prints true if the call returns Null; caught and two predicates
    ' distinguish a missing Sub from a null-pointer error. A build refusal
    ' gives the diagnostic.
    ' Recording run 25 (B4J 10.70): returns Null: true.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Dim p As Person
    Try
        Log(CallSub(p, "Missing") = Null)
    Catch
        Log("caught")
        Log(LastException.Message.Contains("was not found"))
        Log(LastException.Message.Contains("NullPointerException"))
    End Try
End Sub
