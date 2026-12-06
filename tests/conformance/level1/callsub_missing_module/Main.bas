Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q31 of docs/spec/level1.md: Call a missing Sub on a code module?
    ' Prints true if the call returns Null or caught with a missing-Sub
    ' predicate if it raises. A build refusal gives the diagnostic.
    ' Recording run 25 (B4J 10.70): returns Null: true.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Try
        Log(CallSub(Module2, "Missing") = Null)
    Catch
        Log("caught")
        Log(LastException.Message.Contains("was not found"))
    End Try
End Sub
