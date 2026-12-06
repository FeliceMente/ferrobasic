Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q31 of docs/spec/level1.md: Call a missing Sub on an initialized
    ' instance?
    ' Prints caught and true if missing dispatch raises the expected error,
    ' caught and false for a different error, or true alone if it returns
    ' Null. A build refusal gives the diagnostic.
    ' Recording run 25 (B4J 10.70): raises the missing-Sub error:
    ' caught, true.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Dim p As Person
    p.Initialize
    Try
        Log(CallSub(p, "Missing") = Null)
    Catch
        Log("caught")
        Log(LastException.Message.Contains("was not found"))
    End Try
End Sub
